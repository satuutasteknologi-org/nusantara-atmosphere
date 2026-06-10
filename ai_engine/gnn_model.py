import jax
import jax.numpy as jnp
import flax.linen as nn

class MeshMessagePassing(nn.Module):
    """
    Message Passing on the H3 Grid (GNN Core)
    Optimized for XLA compilation.
    """
    latent_dim: int

    @nn.compact
    def __call__(self, node_feats, edge_feats, senders, receivers):
        # Gather sender and receiver features
        sender_feats = node_feats[senders]
        receiver_feats = node_feats[receivers]

        # Concatenate for edge message computation
        edge_inputs = jnp.concatenate([sender_feats, receiver_feats, edge_feats], axis=-1)
        
        # Multi-layer Perceptron for Edge Messages
        msg = nn.Dense(self.latent_dim)(edge_inputs)
        msg = nn.silu(msg)
        msg = nn.Dense(self.latent_dim)(msg)

        # Aggregate messages to receiver nodes (Sum Aggregation)
        # segment_sum ensures O(E) complexity and fits inside JAX XLA
        num_nodes = node_feats.shape[0]
        agg_msg = jax.ops.segment_sum(msg, receivers, num_segments=num_nodes)

        # Update Node State
        node_inputs = jnp.concatenate([node_feats, agg_msg], axis=-1)
        new_node_feats = nn.Dense(self.latent_dim)(node_inputs)
        new_node_feats = nn.silu(new_node_feats)
        new_node_feats = nn.Dense(self.latent_dim)(new_node_feats)

        # Residual connection
        return node_feats + new_node_feats

class NusantaraGraphCast(nn.Module):
    """
    GraphCast-style architecture for Weather Nowcasting.
    Input: T-1 and T0 weather states.
    Output: Delta T+1 (Changes in weather).
    """
    latent_dim: int = 128
    num_mp_steps: int = 8
    out_features: int = 4 # Temp, WindU, WindV, Pressure

    @nn.compact
    def __call__(self, node_inputs, edge_inputs, senders, receivers):
        # 1. Encode into Latent Space
        x_node = nn.Dense(self.latent_dim)(node_inputs)
        x_node = nn.silu(x_node)

        x_edge = nn.Dense(self.latent_dim)(edge_inputs)
        x_edge = nn.silu(x_edge)

        # 2. Message Passing Iterations
        for _ in range(self.num_mp_steps):
            x_node = MeshMessagePassing(self.latent_dim)(x_node, x_edge, senders, receivers)

        # 3. Decode to Weather Delta
        delta = nn.Dense(self.out_features)(x_node)
        return delta
