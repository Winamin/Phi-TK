export type SpringState = { position: number; velocity: number };

// Unit-mass damped spring, integrated analytically so retargeting preserves
// position and velocity at any refresh rate. Angular frequency is in rad/s.
export function advanceSpring(state: SpringState, target: number, seconds: number, frequency = 32, damping = 0.82): SpringState {
  const displacement = state.position - target;
  const decay = Math.exp(-damping * frequency * seconds);
  if (damping === 1) {
    const coefficient = state.velocity + frequency * displacement;
    return {
      position: target + (displacement + coefficient * seconds) * decay,
      velocity: (state.velocity - frequency * coefficient * seconds) * decay,
    };
  }
  const dampedFrequency = frequency * Math.sqrt(1 - damping * damping);
  const coefficient = (state.velocity + damping * frequency * displacement) / dampedFrequency;
  const cosine = Math.cos(dampedFrequency * seconds);
  const sine = Math.sin(dampedFrequency * seconds);
  const offset = displacement * cosine + coefficient * sine;
  return {
    position: target + offset * decay,
    velocity: (dampedFrequency * (coefficient * cosine - displacement * sine) - damping * frequency * offset) * decay,
  };
}
