import React, { useRef, useState } from 'react';
import { Canvas, useFrame } from '@react-three/fiber';
import { OrbitControls, Text, Float } from '@react-three/drei';
import * as THREE from 'three';

interface Slot3DProps {
  position: [number, number, number];
  label: string;
  weight: number;
  onCycleWeight: () => void;
}

function SlotCube({ position, label, weight, onCycleWeight }: Slot3DProps) {
  const meshRef = useRef<THREE.Mesh>(null!);
  const [hovered, setHovered] = useState(false);

  // Determine color based on weight: 1.0 (Yes), 0.5 (Maybe), 0.25 (Possible), 0 (No)
  const color = weight === 1.0 
    ? '#eab308'  // Gold
    : weight === 0.5 
    ? '#a855f7'  // Purple
    : weight === 0.25
    ? '#10b981'  // Emerald
    : '#334155'; // Slate/Dark

  useFrame((_, delta) => {
    if (meshRef.current) {
      if (hovered) {
        meshRef.current.rotation.y += delta * 1.5;
      } else {
        meshRef.current.rotation.y = THREE.MathUtils.lerp(meshRef.current.rotation.y, 0, 0.1);
      }
    }
  });

  return (
    <group position={position}>
      <mesh
        ref={meshRef}
        onClick={(e) => {
          e.stopPropagation();
          onCycleWeight();
        }}
        onPointerOver={(e) => {
          e.stopPropagation();
          setHovered(true);
        }}
        onPointerOut={() => setHovered(false)}
        scale={hovered ? 1.15 : 1.0}
      >
        <boxGeometry args={[0.9, 0.5, 0.4]} />
        <meshStandardMaterial
          color={color}
          roughness={0.2}
          metalness={0.8}
          emissive={hovered ? color : '#000000'}
          emissiveIntensity={hovered ? 0.4 : 0.0}
        />
      </mesh>

      <Text
        position={[0, 0, 0.22]}
        fontSize={0.12}
        color="#ffffff"
        anchorX="center"
        anchorY="middle"
      >
        {label}
      </Text>
    </group>
  );
}

interface ThreeAvailabilityGridProps {
  slots: string[];
  availabilityMap: Record<string, number>;
  onToggleSlot: (slotUtc: string) => void;
  timezone: string;
}

export default function ThreeAvailabilityGrid({
  slots,
  availabilityMap,
  onToggleSlot,
  timezone
}: ThreeAvailabilityGridProps) {
  // Format slot timestamp to short time
  const formatShortTime = (iso: string) => {
    try {
      const d = new Date(iso);
      return d.toLocaleTimeString('en-US', {
        timeZone: timezone,
        hour: 'numeric',
        minute: '2-digit',
        hour12: true
      });
    } catch {
      return iso.slice(11, 16);
    }
  };

  const cols = Math.min(6, slots.length || 1);
  const rows = Math.ceil(slots.length / cols);

  return (
    <div className="w-full h-[400px] rounded-2xl overflow-hidden border border-indigo-500/20 bg-slate-950/80 shadow-2xl relative">
      <div className="absolute top-4 left-4 z-10 text-xs font-mono text-indigo-300 bg-slate-900/80 px-3 py-1.5 rounded-lg border border-indigo-500/30 backdrop-blur-md">
        🎮 3D Interactive Availability Matrix — Click 3D cubes to cycle status
      </div>

      <Canvas camera={{ position: [0, 0, 7], fov: 45 }}>
        <ambientLight intensity={0.7} />
        <pointLight position={[10, 10, 10]} intensity={1.5} />
        <pointLight position={[-10, -10, -10]} intensity={0.5} color="#ec4899" />

        <Float speed={1.2} rotationIntensity={0.2} floatIntensity={0.3}>
          <group position={[-(cols * 1.1) / 2 + 0.55, (rows * 0.7) / 2 - 0.35, 0]}>
            {slots.map((slotUtc, idx) => {
              const r = Math.floor(idx / cols);
              const c = idx % cols;
              const posX = c * 1.1;
              const posY = -r * 0.7;
              const weight = availabilityMap[slotUtc] ?? 0.0;

              return (
                <SlotCube
                  key={slotUtc}
                  position={[posX, posY, 0]}
                  label={formatShortTime(slotUtc)}
                  weight={weight}
                  onCycleWeight={() => onToggleSlot(slotUtc)}
                />
              );
            })}
          </group>
        </Float>

        <OrbitControls enableZoom={true} maxPolarAngle={Math.PI / 2} minPolarAngle={Math.PI / 4} />
      </Canvas>
    </div>
  );
}
