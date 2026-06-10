"use client";

import React, { useState, useEffect } from 'react';
import DeckGL from '@deck.gl/react';
import { H3HexagonLayer } from '@deck.gl/geo-layers';
import { Map } from 'react-map-gl/maplibre';
import 'maplibre-gl/dist/maplibre-gl.css';

// Initial Viewport for Indonesia
const INITIAL_VIEW_STATE = {
  longitude: 118.0,
  latitude: -2.5,
  zoom: 4.5,
  pitch: 45,
  bearing: 0
};

// Mock data generator for H3 indexes (Resolution 4 for visibility at high zoom)
// In production, this data streams via WebSockets from Rust
const MOCK_DATA = [
  { h3: '842a107ffffffff', temperature: 32.5 },
  { h3: '842a105ffffffff', temperature: 28.0 },
  { h3: '842a10bffffffff', temperature: 25.5 },
  { h3: '842a109ffffffff', temperature: 30.0 },
];

export default function WeatherMap() {
  const [data, setData] = useState(MOCK_DATA);

  // Simulate real-time 30s broadcast from Rust backend
  useEffect(() => {
    const interval = setInterval(() => {
      setData(prev => prev.map(d => ({
        ...d,
        temperature: d.temperature + (Math.random() - 0.5) * 2
      })));
    }, 2000);
    return () => clearInterval(interval);
  }, []);

  const layers = [
    new H3HexagonLayer({
      id: 'h3-weather-layer',
      data,
      pickable: true,
      wireframe: false,
      filled: true,
      extruded: true,
      elevationScale: 10000,
      getHexagon: (d: any) => d.h3,
      getFillColor: (d: any) => [
        Math.floor((d.temperature / 40) * 255), // Red channel for heat
        50,
        255 - Math.floor((d.temperature / 40) * 255) // Blue channel for cold
      ],
      getElevation: (d: any) => d.temperature * 10,
      transitions: {
        getFillColor: 1000,
        getElevation: 1000,
      }
    })
  ];

  return (
    <div className="relative w-full h-screen bg-slate-900">
      <DeckGL
        initialViewState={INITIAL_VIEW_STATE}
        controller={true}
        layers={layers}
        getTooltip={({object}: any) => object && `H3: ${object.h3}\nTemp: ${object.temperature.toFixed(1)}°C`}
      >
        <Map
          mapStyle="https://basemaps.cartocdn.com/gl/dark-matter-gl-style/style.json"
        />
      </DeckGL>
      
      {/* UI Overlay */}
      <div className="absolute top-6 left-6 z-10 bg-black/60 backdrop-blur-md p-6 rounded-2xl border border-white/10 shadow-2xl">
        <h1 className="text-3xl font-bold bg-gradient-to-r from-blue-400 to-emerald-400 bg-clip-text text-transparent">
          Nusantara Atmosphere
        </h1>
        <p className="text-slate-300 mt-2 text-sm font-mono">
          Hyper-Local Weather Intelligence
        </p>
        <div className="mt-4 flex items-center gap-2">
          <div className="w-2 h-2 rounded-full bg-emerald-500 animate-pulse"></div>
          <span className="text-xs text-emerald-400 font-mono tracking-wider">LIVE 30s SYNC (RUST WS)</span>
        </div>
      </div>
    </div>
  );
}
