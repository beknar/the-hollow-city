# The Hollow City

**The Hollow City** is an over-the-shoulder, third-person cyberpunk action-RPG shooter built in **Rust**, set in a single seamless, rain-soaked dystopian metropolis. Blend tactical gunplay, kinetic melee combat, and class-based abilities as you explore enterable city interiors, shatter destructible cover, take on quests, trade with local vendors, and topple squad-leading bosses.

---

## Key Features

- **Over-the-Shoulder Hybrid Combat**: Fluidly combine precision gunplay (ADS, recoil, fire modes) with combo-driven melee combat, dodges, and parries.
- **Neon-Noir Dystopian Aesthetic**: Rain-slicked asphalt streets, volumetric mist, vibrant magenta/cyan/red neon reflections, dark tactical gear, and a moody electronic synth & rain soundscape.
- **Single Seamless City with Immersive Interiors**: Walk directly off the street into nearly every building—apartments, hotels, shops, bars, and offices—without loading screens. Only designated **Dungeon** buildings transition into instanced multi-stage combat gauntlets.
- **Destructible Environments**: Cover, interior walls, storefronts, pillars, and neon signage fracture and collapse under sustained damage, dynamically reshaping combat arenas.
- **5 Playable Character Classes & Per-Level Upgrades**: Earn XP to level up and upgrade abilities at **every single level**:
  - **Soldier** — Frontline tactical firearms, ordnance, and battlefield control.
  - **Medic** — Combat sustain, nanite healing fields, shields, and bio-tech utility.
  - **Mage** — Techno-arcane / psionic energy projection, area denial, and elemental bursts.
  - **Mechanic** — Deployable turrets, drones, hacking, traps, and heavy engineering melee.
  - **Martial Artist** — High-mobility CQC combos, parries, kinetic bursts, and gun-fu fluidity.
- **Living World & Tactical Encounters**: Main campaign, district side quests, in-world vendors, and **Bosses that actively command squads of smaller enemies** with buffs, formations, and reinforcements.

---

## Tech Stack & Platforms

- **Language & Engine**: Rust + [Bevy](https://bevyengine.org/) (`wgpu` renderer)
- **3D Asset Pipeline**: Modeled, rigged, and animated in **Blender** via the **Blender MCP server**, exported as **glTF 2.0 (`.glb`)**
- **Supported Targets**:
  - **Windows** (Vulkan / DX12)
  - **Linux** (Vulkan)
  - **Android** (Vulkan / GLES3, touch + gamepad)
  - **WebAssembly / WebGPU** (`wasm32-unknown-unknown`)

---

## Documentation

- **[SPEC.md](SPEC.md)** — Full product vision, visual/HUD direction, class & progression design, world architecture, destructibles, technical architecture, and roadmap.
- **[AGENTS.md](AGENTS.md)** — Operational guide for AI agents covering repository conventions, Rust/Bevy cross-platform rules, Blender MCP modeling/rigging/export standards, and verification commands.
