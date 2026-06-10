import jax
import jax.numpy as jnp
import optax
from gnn_model import NusantaraGraphCast

def create_mock_graph():
    # 1000 nodes, 6000 edges (approx 6 neighbors per H3 node)
    num_nodes = 1000
    num_edges = 6000
    
    node_inputs = jnp.ones((num_nodes, 10)) # 10 input features
    edge_inputs = jnp.ones((num_edges, 3)) # 3 edge features
    senders = jnp.arange(num_edges) % num_nodes
    receivers = (jnp.arange(num_edges) + 1) % num_nodes
    
    return node_inputs, edge_inputs, senders, receivers

def train():
    print("Initializing Nusantara GraphCast JAX XLA Engine...")
    model = NusantaraGraphCast(latent_dim=64, num_mp_steps=4)
    
    node_in, edge_in, senders, receivers = create_mock_graph()
    
    # Initialize parameters
    rng = jax.random.PRNGKey(0)
    params = model.init(rng, node_in, edge_in, senders, receivers)
    
    # Optimizer
    optimizer = optax.adam(learning_rate=1e-3)
    opt_state = optimizer.init(params)
    
    # JIT-compiled training step
    @jax.jit
    def step(params, opt_state, node_in, edge_in, senders, receivers, targets):
        def loss_fn(p):
            preds = model.apply(p, node_in, edge_in, senders, receivers)
            return jnp.mean((preds - targets) ** 2)
            
        loss, grads = jax.value_and_grad(loss_fn)(params)
        updates, new_opt_state = optimizer.update(grads, opt_state, params)
        new_params = optax.apply_updates(params, updates)
        return new_params, new_opt_state, loss

    # Mock Targets
    targets = jnp.ones((1000, 4)) * 0.5
    
    print("Starting Training Loop (XLA Compiled)...")
    for epoch in range(10):
        params, opt_state, loss = step(params, opt_state, node_in, edge_in, senders, receivers, targets)
        if epoch % 2 == 0:
            print(f"Epoch {epoch} | Loss: {loss:.4f}")

if __name__ == "__main__":
    train()
