# The Hollow City — Project Specification (`SPEC.md`)

## 1. Executive Summary & Vision

**The Hollow City** is an over-the-shoulder, third-person action-RPG shooter set in a dense, rain-soaked, dystopian near-future metropolis. Players navigate a single seamless neon-lit city—combining tactical gunplay, kinetic melee combat, class-based abilities, and destructible urban environments—to survive, complete quests, trade with local vendors, and dismantle the factions controlling the city.

### Core Design Pillars
1. **Fluid Hybrid Combat**: Seamless switching between precision over-the-shoulder gunplay, responsive close-quarters melee combos, and class abilities.
2. **Dense, Enterable Single City**: Almost every building in the city features a seamlessly enterable, immersive interior without loading screens; only dedicated **Dungeon** buildings transition into instanced combat gauntlets.
3. **Reactive & Destructible Urban Space**: Cover, storefronts, neon signage, pillars, and street props fracture and collapse under sustained fire or melee impact, dynamically reshaping sightlines and tactics.
4. **Class Identity & Per-Level Growth**: Five distinct playable classes (**Soldier**, **Medic**, **Mage**, **Mechanic**, **Martial Artist**) backed by an XP progression system where abilities upgrade at every level.
5. **Cross-Platform Rust Architecture**: Built in Rust for **Windows**, **Linux**, **Android**, and **WebAssembly / WebGPU (WASM)**, with all 3D models, rigs, and animations authored in **Blender via the Blender MCP server**.

---

## 2. Visual & Audio Direction

Derived directly from the project's concept media, the visual identity blends neo-noir cyberpunk realism with readable, high-contrast gameplay silhouettes.

### Visual Aesthetic
- **Setting & Lighting**: Perpetual twilight/nighttime urban canyons lined with towering, weathered skyscrapers. Heavy rainfall streaks through volumetric mist and street-level haze.
- **Reflections & Palette**: Wet dark asphalt streets and puddles act as rough mirrors reflecting vibrant **magenta, hot pink, electric cyan, deep purple, and crimson** neon signage.
- **Signage & Worldbuilding**: Dense vertical and horizontal illuminated billboards, holographic storefronts, and bilingual (e.g., Japanese/English-inspired) urban typography. *(Note: All in-world brands, logos, and signage must be original IP—never reuse third-party trademarks.)*
- **Characters & Gear**: All playable characters are **young, beautiful women** styled after the canonical reference `.glb` models in `examples/` (`Soldier.glb`, `Mage.glb`, `MartialArtist.glb`; with **Medic** and **Mechanic** derived from these examples). Attire is grounded, dark tactical near-future gear—ribbed armored jackets, matte tactical harnesses, pouches, gloves, subtle emissive cybernetics, and realistic-futuristic modular firearms with rails and optics.

### Camera & Perspective
- **Primary View**: Over-the-shoulder (OTS) third-person camera positioned behind and slightly off-center (defaulting left-side character framing, with shoulder-swap support).
- **Aiming Down Sights (ADS)**: Smoothly dollies forward and tighter over the weapon shoulder to heighten precision and immersion during gunplay.
- **Melee Framing**: Pulls back slightly during melee combos and dodges to preserve spatial awareness of flanking enemies.

### Heads-Up Display (HUD)
Minimalist, crisp, diegetic-leaning cyberpunk UI anchored to the four screen corners and center:
- **Center Reticle**: Glowing red-orange circular aiming reticle with a central dot and four cardinal tick marks. Expands dynamically with weapon bloom/recoil and shifts shape/accent during melee lock-on or ability targeting.
- **Top-Left (Vitals)**: Pulse/ECG icon + numeric HP readout (e.g., `120/120`), stacked bright white Health bar above a bright cyan Shield/Energy bar.
- **Top-Right (Minimap & Location)**: Dark semi-transparent circular radar showing road geometry, north indicator, player directional chevron, and red enemy/POI markers. Displays current district name and in-game 24-hour clock directly beneath.
- **Bottom-Left (Ammunition & Charge)**: Bullet icon, large current magazine count, reserve ammo count, fire-mode indicator (`AUTO` / `BURST` / `SEMI`), and a segmented horizontal bar for magazine/ability charges.
- **Bottom-Right (Loadout & Objective)**: Solid white silhouette of the equipped weapon, weapon designation (e.g., `RAVEN-9`), and the active quest objective prefixed with a triangular alert icon.

### Audio Direction
- **Soundtrack**: Moody, atmospheric electronic synth pads, deep sub-bass pulses, and adaptive combat layers that intensify during boss encounters and dungeon runs.
- **Ambience**: Continuous layered rain (rooftops, asphalt splatter, indoor muffled rain when entering buildings), distant sirens, humming neon transformers, and muffled street traffic.
- **Combat Audio**: Punchy ballistic transients, shell casings on wet concrete, metallic melee impacts, energy discharges, and material-specific destruction foley (shattering glass, crumbling concrete, sparking electronics).

---

## 3. Core Gameplay & Combat Systems

### Hybrid Gunplay & Melee
- **Gunplay**: Projectile and hitscan hybrid ballistics (fast projectiles with tracer visibility for readability), recoil patterns, ADS zoom, reload mechanics, fire-mode switching, and weak-point multipliers.
- **Melee Combat**: Light/heavy attack chains, directional lunges, timed parries/blocks, stagger breaks, and seamless weapon-to-melee cancel windows (e.g., shooting to stagger, dashing in for a melee finisher).
- **Movement**: Walk, sprint, crouch/cover-hug, dodge roll/dash with i-frames, vaulting over low cover, and class-specific traversal tools.

### Destructible Environments
- **Damageable Props & Architecture**: Concrete barriers, interior drywall/partitions, glass storefronts, wooden crates, vending machines, vehicles, support facades, and hanging neon signs track structural HP.
- **Multi-Stage Degradation**:
  1. *Intact* -> *Damaged* (decals, cracks, sparks, flickering neon) -> *Fractured/Destroyed* (swaps to pre-fractured Blender debris chunks with physics impulses and particle bursts).
- **Tactical Impact**: Destroying cover exposes entrenched enemies (or the player); breaking interior walls opens flanking routes; shattering neon signs/lights alters local lighting and triggers electrical hazards.
- **Structural Guardrails**: Load-bearing exterior shells of buildings and dungeon portals remain indestructible to prevent soft-locks and out-of-bounds exploits, while interior partitions and tactical cover remain richly destructible.

---

## 4. Character Classes & Progression

### Playable Classes
Every class can use both firearms and melee weapons, but each brings distinct base proficiencies, signature weapons, and active/passive ability trees:

| Class | Role & Playstyle | Signature Weapons | Core Ability Themes |
| :--- | :--- | :--- | :--- |
| **Soldier** | Frontline tactical combatant; sustained firepower & battlefield control | Assault rifles, battle rifles, tactical combat knives | Ballistic overdrive, tactical grenades, suppressive barrier, armor-piercing rounds |
| **Medic** | Combat sustain & bio-tech support; survivability and debuff control | SMGs, precision pistols, neural/surgical blades | Nanite healing field, emergency stim/self-revive, cryo/toxin canisters, kinetic shield projection |
| **Mage** | High-impact techno-arcane / psionic caster; area denial & elemental bursts | Energy conduits, rail-pistols, plasma-etched blades | Arc-lightning chains, gravity singularities, phase blink, thermal/void overloads |
| **Mechanic** | Tactical engineer & drone operator; zone control & environmental manipulation | Shotguns, rivet/coil launchers, heavy powered wrenches | Deployable auto-turrets, recon/combat drones, remote hack/EMP, scrap-armor fortification |
| **Martial Artist** | High-mobility CQC specialist; combo mastery & gun-fu fluidity | Cyber-knuckles, katanas, tonfas, rapid sidearms | Kinetic dash-strikes, bullet deflection/parry, shockwave slams, adrenaline focus state |

### XP & Per-Level Upgrade System
- **XP Sources**: Defeating enemies and bosses, completing main and side quests, clearing dungeons, discovering city locations, and environmental objectives.
- **Leveling Loop**:
  - Every level gained grants **+1 Ability Upgrade Point** and modest baseline vitality/energy scaling.
  - Players **must be able to upgrade an ability at every level**, ensuring constant, tangible power growth without "dead levels."
  - Each class features **4 Active Abilities** and **3 Core Passives**, each with multi-rank upgrades (e.g., Rank 1–5) plus branching **Specialization Modifiers** at key milestone ranks (e.g., Rank 3 and Rank 5) that alter behavior (e.g., Medic's healing field also damages enemies, or Mechanic's turret converts into a mobile spider-drone).

---

## 5. World Design: The Hollow City

### Single Seamless City Structure
The entire game takes place within one dense, vertical, interconnected city divided into distinct districts:
1. **Neon Core (Commercial Hub)**: Rain-slick avenues, hotels, cyber-clinics, arcades, black-market vendors, and dense street life.
2. **Corporate Spires**: High-security glass-and-steel towers, elevated walkways, armored patrols, and data vaults.
3. **Industrial Undercity**: Foundries, power conduits, toxic runoff canals, mechanic workshops, and heavy machinery.
4. **The Warrens (Residential Slums)**: Stacked micro-apartments, tangled cables, rooftop bridges, and gang territory.
5. **Sunken Transit**: Flooded subway tunnels, abandoned maglev stations, and smuggler passages connecting districts.

### Immersive Interiors vs. Dungeon Buildings
- **Immersive Interiors (Default — Majority of Buildings)**:
  - Players can walk directly through doors, lobbies, broken windows, and fire escapes into multi-room interiors (apartments, shops, bars, offices, hotels, rooftops) **with zero loading screens**.
  - Achieved via **world-partition streaming**, **portal/occlusion culling**, and **LOD swapping** so interior geometry and lights stream in smoothly as the player approaches.
  - Interiors contain loot, lore terminals, side quest NPCs, vendors, ambush encounters, and destructible walls/shortcuts.
- **Dungeon Buildings (Explicit Exception)**:
  - Designated landmark buildings (e.g., *Syndicate Data Hub*, *Abandoned Bio-Foundry*, *Apex Tower Vault*) serve as **Dungeons**.
  - Interacting with or crossing a dungeon's sealed threshold transitions the player into a **dedicated, self-contained dungeon instance** with bespoke multi-stage encounters, locked security gates, puzzles, environmental hazards, and a culminating boss arena.

---

## 6. Quests, Vendors, Enemies & Bosses

### Quests
- **Main Quest**: A multi-act narrative campaign following the protagonist's infiltration of the city's ruling syndicate and the truth behind the city's "Hollow" neural grid. Progresses across districts and culminates in major Dungeon assaults.
- **Side Quests**: District-driven contracts, NPC rescue/retrieval missions, bounty hunts, faction rivalries, and hidden interior mysteries that unlock rare gear, vendor tiers, and lore.

### Vendors & Economy
- **In-World Vendors**: Located inside immersive interiors (weapon smiths, cyber-medics, black-market brokers, scrap mechanics) with distinct inventories and reputations.
- **Services**: Buy/sell firearms, melee weapons, attachments/mods, armor pieces, ammo, consumables, and class-specific crafting/upgrade components using city currency (**Credits**).

### Enemies & Squad-Leading Bosses
- **Enemy Archetypes**:
  - *Grunts / Troopers*: Ranged suppression, cover usage.
  - *Rushers / Bruisers*: Aggressive melee flankers that force movement.
  - *Snipers / Techs*: Long-range laser sights, drone deployment, or shield drones.
  - *Heavies / Mechs*: Armored units with weak points and destructive weaponry.
- **Bosses Leading Smaller Enemies**:
  - Every boss encounter is designed around **command-and-squad dynamics** rather than a lone bullet sponge.
  - **Squad Leadership Mechanics**: Bosses issue audible/visual tactical orders (e.g., *Flank*, *Focus Fire*, *Shield Wall*), grant nearby minions aura buffs (damage boost, overshields, speed), and call in reinforcements during phase transitions.
  - **Counterplay**: Eliminating lieutenants/minions disrupts the boss's buffs or exposes armor plating, while destroying arena cover alters both the boss's and squad's positioning.

---

## 7. Technical Architecture (Rust & Cross-Platform)

### Core Technology Stack
- **Language**: **Rust** (Edition 2024 / latest stable).
- **Game Engine**: **Bevy** (ECS architecture, modular plugins, native `wgpu` renderer, glTF 2.0 loader, cross-platform input/audio).
- **Physics & Collisions**: **Avian3D** (or `bevy_rapier3d`) for rigid-body dynamics, character controllers, raycasting, and destructible debris simulation.
- **Rendering Backend**: `wgpu` targeting **DX12/Vulkan** (Windows), **Vulkan** (Linux), **Vulkan/GLES3** (Android), and **WebGPU** (WebAssembly).
- **Serialization & Data**: `serde` + RON/JSON for quest graphs, class ability tables, vendor inventories, loot tables, and save files.

### Multi-Platform Requirements

| Platform | Graphics API | Input Support | Key Technical Constraints |
| :--- | :--- | :--- | :--- |
| **Windows** | Vulkan / DX12 | Mouse + Keyboard, Gamepad | Full fidelity PBR, SSR/planar wet reflections, volumetric fog, high debris count |
| **Linux** | Vulkan | Mouse + Keyboard, Gamepad | Full parity with Windows; Wayland & X11 windowing support |
| **Android** | Vulkan (GLES3 fallback) | Touch virtual sticks/buttons + Bluetooth Gamepad | Scaled texture resolution, reduced particle/debris budgets, thermal-aware FPS cap |
| **WebAssembly / WebGPU** | WebGPU (`wasm32-unknown-unknown`) | Mouse + Keyboard (Pointer Lock), Gamepad | Async HTTP asset streaming, strict VRAM/uniform limits, no blocking std I/O, single-threaded-safe ECS scheduling |

### Proposed Crate / Module Structure
```text
the-hollow-city/
├── Cargo.toml                  # Workspace manifest
├── crates/
│   ├── hollow_core/            # Shared types, math, save schemas, game state machine
│   ├── hollow_combat/          # Gunplay, melee combos, hitboxes, damage & status effects
│   ├── hollow_classes/         # 5 classes, XP curve, per-level ability upgrades
│   ├── hollow_world/           # City districts, streaming, immersive interiors, dungeon transitions
│   ├── hollow_destruction/     # Structural HP, fracture mesh swapping, debris pooling
│   ├── hollow_ai/              # Enemy behaviors, navmesh, boss squad-command system
│   ├── hollow_quests/          # Main/side quest graphs, dialogue, vendors, economy
│   ├── hollow_ui/              # Cyberpunk HUD, minimap, inventory, skill upgrade screen
│   └── hollow_app/             # Platform entrypoints (Desktop, Android, WASM/WebGPU)
├── assets/                     # Exported .glb models, textures, shaders, audio, RON data
├── blender/                    # Source .blend files & Blender MCP generation scripts
└── docs/                       # Extended design docs, art bibles, architecture ADRs
```

---

## 8. 3D Asset Pipeline (Blender MCP)

All 3D models, character rigs, and animations are created in **Blender** orchestrated via the **Blender MCP server**.

### Pipeline Rules
1. **Source & Export Separation**: Authoring happens in `.blend` files under `blender/`; game-ready exports are written as binary **glTF 2.0 (`.glb`)** under `assets/models/`.
2. **Scale & Orientation**: `1 Blender Unit = 1 Meter`. Characters face `-Y` in Blender so glTF export aligns with Bevy's `-Z` forward, `+Y` up convention.
3. **Rigging & Animation**:
   - Unified humanoid armature skeleton across playable classes and humanoid enemies to maximize animation retargeting.
   - Animations stored as named **NLA Strips** (e.g., `idle_aim`, `walk_aim`, `sprint`, `melee_light_01`, `melee_heavy`, `reload`, `dodge`, `hit_react`, `death`).
4. **PBR Materials**: Strictly Metallic-Roughness workflow (Principled BSDF) with ORM-packed textures (`Ambient Occlusion`, `Roughness`, `Metallic`) and Emissive maps for neon/cybernetics.
5. **Destructible Assets**: Modeled in Blender with an intact mesh (`*_intact`) and pre-fractured cell-fracture variants (`*_fractured`) exported with matching pivots and simplified convex collision hulls.
6. **Performance Budgets**: Generate LOD0–LOD2 variants for city buildings and props to ensure smooth performance on Android and WebGPU.

---

## 9. Development Roadmap

- **Milestone 1 — Vertical Slice**: Single rain-soaked city block, 1 enterable immersive interior, 1 playable class (Soldier), OTS gunplay + melee, destructible street cover, basic HUD, running on Windows/Linux and WASM/WebGPU.
- **Milestone 2 — Classes & Progression**: All 5 classes implemented with XP and per-level ability upgrades; Android build with touch/gamepad controls operational.
- **Milestone 3 — World, Vendors & Squad Bosses**: Multi-district streaming, dozens of seamless interiors, vendor shops, side quests, and first squad-leading Boss encounter.
- **Milestone 4 — Dungeons & Main Campaign**: Instanced Dungeon buildings, full Main Quest arc, balance pass, LOD/memory optimization across all four target platforms.
