# The Hollow City — Game Design Document (`GDD.md`)

> Derived from [SPEC.md](SPEC.md) and aligned with [AGENTS.md](AGENTS.md). This document specifies the complete gameplay systems, content design, and the concrete technology stack used to build **The Hollow City** across Windows, Linux, Android, and WebAssembly / WebGPU.

---

## 1. Game Overview & Core Loop

**The Hollow City** is an over-the-shoulder (OTS), third-person cyberpunk action-RPG shooter set in a single rain-soaked dystopian city. Players seamlessly combine firearms, melee combos, and class abilities in destructible urban spaces while exploring enterable buildings, trading with vendors, completing quests, and defeating squad-leading bosses.

### Core Gameplay Loop
1. **Explore**: Traverse the seamless neon-lit city streets and walk directly into immersive building interiors (apartments, hotels, shops, clinics, bars, offices) with no loading screens.
2. **Engage**: Fight faction squads and command-driven bosses using hybrid gunplay + melee combat, leveraging or destroying urban cover and interior walls.
3. **Progress**: Earn XP and Credits from combat, quests, and exploration. Level up to unlock/upgrade class abilities at **every single level**.
4. **Gear Up**: Visit in-world vendors inside immersive interiors to buy/upgrade weapons, armor, attachments, and consumables.
5. **Breach Dungeons**: Enter dedicated **Dungeon** buildings (instanced multi-stage strongholds) to clear high-stakes gauntlets, defeat major squad-leading bosses, and advance the Main Quest.

---

## 2. Concrete Technology Stack

Every technology below is selected to guarantee **Rust-native performance**, **single-codebase portability across Windows, Linux, Android, and WebAssembly/WebGPU**, and seamless integration with the **Blender MCP** 3D asset pipeline.

| Layer / Subsystem | Selected Technology | Rationale & Cross-Platform Notes |
| :--- | :--- | :--- |
| **Language & Workspace** | **Rust** (Edition 2024, Cargo Workspace) | Memory safety, zero-cost abstractions, native compilation to desktop/mobile and `wasm32-unknown-unknown`. |
| **Game Engine** | **Bevy** (0.16+ ECS, `wgpu` renderer) | Modular plugin architecture, native glTF 2.0 loader, PBR pipeline, bloom/tonemapping, and first-class WebGPU + Android support. |
| **Graphics Backend** | **`wgpu`** (via Bevy) | DX12/Vulkan (Windows), Vulkan (Linux), Vulkan/GLES3 (Android), WebGPU (WASM). |
| **Physics & Collisions** | **`avian3d`** | Pure-Rust, Bevy-ECS-native rigid bodies, swept shape-casts, raycasts, and `FixedUpdate` determinism; compiles cleanly to WASM and Android with no C++ FFI. |
| **Input Abstraction** | **`leafwing-input-manager`** | Action-mapped controls across Mouse+Keyboard (Pointer Lock on WASM), Gamepad (`gilrs`), and custom Bevy UI touch controls on Android. |
| **Navigation & AI Pathing** | **`oxidized_navigation`** (or `vleue_navigator`) | Tile-based 3D NavMesh generation directly from physics colliders with incremental tile rebuilds when destructible walls/cover shatter. |
| **Audio Engine** | **`bevy_kira_audio`** | Supports adaptive multi-stem synth music, spatial combat SFX, and real-time low-pass filtering (muffling rain/street ambience when walking indoors) across Desktop, Android, and WASM. |
| **UI & Cyberpunk HUD** | **`bevy_ui`** + Custom **WGSL** UI Shaders | Renders the 4-corner HUD, glowing red-orange reticle, circular clipped minimap (`RenderTarget`), skill upgrade tree, and vendor screens. |
| **Particles & VFX** | **`bevy_hanabi`** (Desktop/WebGPU) + Instanced Mesh Fallback (Android/Low) | GPU-driven rain streaks, muzzle flashes, sparks, and energy effects with automatic quality-tier scaling. |
| **Data & Serialization** | **`serde`** + **`ron`** + **`bevy_common_assets`** | Human-readable `.ron` files under `assets/data/` for classes, weapons, quests, squads, and vendors; streamed via `AssetServer` (zero `std::fs` in runtime systems). |
| **Save Persistence** | Platform-abstracted `hollow_core::save` (`ron`/`postcard` + `directories` on Desktop, NDK app dir on Android, `web_sys` `IndexedDB`/`localStorage` on WASM) | Ensures seamless save/load without blocking I/O on WASM. |
| **3D Authoring & Rigging** | **Blender 4.x** + **Blender MCP Server** (`bpy` scripts) | Programmatic & interactive modeling, unified humanoid rigging, NLA animation baking, and **Cell Fracture** destructibles. |
| **Asset Exchange & Compression** | **glTF 2.0 (`.glb`)** + **`gltf-transform`** + **KTX2 / Basis Universal** (`toktx`) | Fast runtime loading via Bevy's glTF loader; Basis Universal GPU texture compression keeps WASM downloads and Android APK sizes small. |
| **WASM Packaging** | **`trunk`** + **`wasm-bindgen`** + **`wasm-opt`** (Binaryen) | Builds optimized `.wasm` + JS glue + Brotli/Gzip bundles targeting WebGPU browsers. |
| **Android Packaging** | **`cargo-apk`** (or **`xbuild`**) + Android NDK | Produces signed ARM64 (`aarch64-linux-android`) APKs/AABs with bundled `assets/`. |
| **Fast Linking (Dev)** | **`lld`** (Windows/Linux) or **`mold`** (Linux) | Cuts Rust + Bevy incremental link times from ~15–30s down to ~1–3s. |
| **Testing & Benchmarking** | **`cargo test`**, **`proptest`**, **`wasm-bindgen-test`**, **`criterion`**, **`tracy`** (via `bevy/trace_tracy`) | Headless ECS integration tests, property-based invariants, WASM browser tests, CPU microbenchmarks, and frame/memory profiling. |

---

## 3. Camera, Controls & Combat Design

### Over-the-Shoulder Camera
- **Default Framing**: Positioned behind and slightly right of the protagonist's left shoulder (matching the concept media), keeping the character on the left third and the aiming lane clear. Includes a shoulder-swap toggle.
- **Aiming Down Sights (ADS)**: Smoothly interpolates FOV (e.g., `65° -> 48°`) and dollies forward over the weapon shoulder.
- **Collision & Melee Pull-Back**: Uses an `avian3d` sphere-cast spring arm so walls/interiors never clip the camera; pulls back slightly during melee combos for 360° situational awareness.

### Hybrid Gunplay & Melee Combat
- **Gunplay**:
  - Ballistic hitscan for ultra-fast rounds (pistols/rifles) paired with visible tracer meshes; physical projectiles for ordnance, coil launchers, and Mage energy bolts.
  - Per-weapon recoil curves, dynamic reticle bloom, magazine/reserve ammo, fire modes (`AUTO`, `BURST`, `SEMI`), and headshot/weak-point multipliers (`1.5x–2.0x`).
- **Melee Combat**:
  - 3-hit light combo chain, charged heavy attack (breaks guards/cover), directional gap-closing lunge, and timed block/parry window (deflects melee and, for Martial Artist, bullets).
  - **Hybrid Cancel Windows**: Firing can cancel melee recovery frames, and melee/dodge can cancel reload or recoil recovery—rewarding aggressive gun-and-blade flow.
- **Movement & Cover**:
  - Walk, sprint, crouch, directional dodge/dash with invulnerability frames (i-frames), and low-cover vaulting.

---

## 4. Character Classes & Per-Level Progression

### The 5 Playable Classes
All five playable characters are **young, beautiful women** whose visual styling, proportions, and PBR fidelity match the canonical reference models in `examples/` (`examples/Soldier.glb`, `examples/Mage.glb`, `examples/MartialArtist.glb`). Because no reference models exist for **Medic** or **Mechanic**, those two character models are derived from the three existing example models with class-specific tactical/cyberpunk gear.

All classes can equip firearms and melee weapons, with class-specific passive bonuses and 4 Active Abilities + 3 Core Passives:

1. **Soldier** (*Tactical Frontline*)
   - *Active Abilities*: **Overdrive Magazine** (rapid fire + zero recoil), **Concussion Frag** (high structural/cover damage), **Ballistic Deploy-Shield** (mobile directional cover), **Tactical Barrage** (armor-piercing burst).
   - *Passives*: Weapon Handling, Tactical Plating, Suppression Specialist.
2. **Medic** (*Combat Bio-Tech*)
   - *Active Abilities*: **Nanite Field** (AoE heal + cleanse), **Adrenaline Injector** (instant burst heal + speed + self-revive charge), **Bio-Toxin Canister** (corrosive DoT + armor shred), **Aegis Pulse** (overshield wave).
   - *Passives*: Cellular Regen, Field Triage, Bio-Catalyst.
3. **Mage** (*Techno-Arcane / Psionic*)
   - *Active Abilities*: **Arc Chain** (bouncing lightning that stuns tech/shields), **Gravity Well** (pulls enemies & loose debris inward), **Phase Blink** (short-range teleport through cover), **Nova Overload** (explosive thermal/void discharge).
   - *Passives*: Neural Conduit, Resonance Surge, Energy Siphon.
4. **Mechanic** (*Engineering & Drones*)
   - *Active Abilities*: **Auto-Turret** (deployable suppressive sentry), **Hunter Drone** (flanking aerial drone), **EMP Breach** (disables enemy tech/shields + blasts destructibles), **Scrap Fortify** (reinforces armor & repairs deployables).
   - *Passives*: Salvage Master, Overclocked Servos, Structural Demolition.
5. **Martial Artist** (*CQC & Gun-Fu*)
   - *Active Abilities*: **Kinetic Dash-Strike** (high-speed slash/palm through targets), **Deflect Stance** (parries melee & reflects incoming gunfire), **Seismic Slam** (AoE stagger + shatters nearby cover), **Flow State** (slow-mo perception/attack speed surge).
   - *Passives*: Momentum Combo, Iron Body, Gun-Fu Fluidity.

### XP & Per-Level Ability Upgrades
- **Level Cap (Initial Release)**: Level 30 (extensible via `.ron` XP table).
- **Every Level Matters**: Each level grants **+1 Ability Upgrade Point** (no empty levels) plus incremental HP/Shield scaling.
- **Upgrade Structure**:
  - Each Active Ability and Passive has **5 Ranks** (damage, radius, cooldown, duration, or utility scaling).
  - **Milestone Branches at Rank 3 and Rank 5**: Players choose between 2 transformative augmentations (e.g., *Mechanic's Auto-Turret Rank 3*: Twin-Barrel Suppression vs. Rocket Mortar; *Medic's Nanite Field Rank 5*: Damages enemies inside vs. Grants Overshield).

---

## 5. World Architecture: Seamless City, Immersive Interiors & Dungeons

### District Layout (Single Seamless World)
The city is partitioned into a 2D spatial grid of streaming chunks (`64m x 64m` cells) across 5 contiguous districts:
1. **Neon Core**: Dense commercial avenues, hotels, cyber-clinics, arcades, black-market shops.
2. **Corporate Spires**: High-tech plazas, glass atriums, skybridges, security checkpoints.
3. **Industrial Undercity**: Power stations, foundries, mechanic yards, steam pipes.
4. **The Warrens**: Vertical micro-apartments, neon alleys, rooftop bridges, gang hideouts.
5. **Sunken Transit**: Flooded tunnels, abandoned maglev platforms, smuggler shortcuts.

### Immersive Interiors (Seamless Default)
- **Rule**: Nearly every building in the city can be entered directly from the street, alley, or rooftop with **zero loading screens**.
- **Technical Realization**:
  - Modular architectural kits authored in Blender (`exterior_facade`, `doorway_portal`, `interior_room_modules`, `stairwells`).
  - **Portal & Distance Culling**: Interior meshes, props, and point lights stream in within a proximity radius and render when doorways/windows are within frustum/portal bounds, keeping draw calls within Android/WebGPU budgets.
  - **Audio Transition**: Crossing an interior doorway trigger volume smoothly applies a low-pass filter to exterior rain/city ambience.

### Dungeon Buildings (Instanced Exception)
- **Rule**: Only buildings containing **Dungeons** break seamless entry, using distinct fortified thresholds/airlocks (e.g., *Syndicate Data Hub*, *Bio-Foundry Core*, *Apex Vault*).
- **Technical Realization**: Interacting with the Dungeon airlock triggers a brief diegetic transition (elevator/airlock cycle) that unloads city chunks and loads the dedicated Dungeon scene with bespoke lighting, scripted multi-stage encounters, puzzles, and a final Boss arena.

---

## 6. Destructible Environments

### Material & Structural Tiers
1. **Tier 1 — Clutter & Glass**: Crates, bottles, storefront windows, office partitions (low HP, instant shatter).
2. **Tier 2 — Tactical Cover & Neon**: Concrete jersey barriers, vending machines, cars, hanging neon signs (medium HP; neon signs spark and cut local emissive light when destroyed).
3. **Tier 3 — Interior Walls & Pillars**: Drywall, brick dividers, interior columns (high HP; breaking opens new flanking routes and triggers incremental `oxidized_navigation` NavMesh tile updates).
4. **Tier 4 — Structural Shells**: Load-bearing building exteriors, street floor slabs, and Dungeon portals (indestructible to guarantee world integrity).

### Runtime Execution & Pooling
- Each destructible entity holds `StructuralHealth`, `DamageStage` (`Intact`, `Cracked`, `Destroyed`), intact `.glb` handle, and pre-fractured `.glb` handle (generated via Blender Cell Fracture).
- **Debris Ring Buffer**: Active physics debris chunks are strictly capped by platform quality tier (`Desktop: 120`, `WebGPU: 60`, `Android: 40`) with a 6–10s TTL fade/despawn.

---

## 7. Quests, Vendors, Enemies & Squad-Leading Bosses

### Quests & Vendors
- **Main Quest**: 5-Act campaign investigating the city's "Hollow" neural control grid, spanning all 5 districts and culminating in 3–5 major Dungeon breaches.
- **Side Quests**: 20+ district contracts (rescues, data heists, interior clearances, vendor supply runs, bounty targets).
- **In-World Vendors**: Physical NPCs inside immersive interiors (Armory, Cyber-Clinic, Scrap Yard, Black Market) with tiered stock unlocked via XP/district progress.

### Enemies & Squad-Leading Bosses
- **Regular Enemies**: Faction-themed Troopers (ranged cover), Rushers (melee), Snipers/Techs (drones/lasers), and Heavies (armored).
- **Boss Squad-Command Architecture**:
  - Boss entities own a `BossSquadController` component linked to `3–8` subordinate minion entities.
  - Bosses periodically broadcast **Tactical Orders** (`FocusFire`, `FlankPlayer`, `ShieldWall`, `CallReinforcements`) with audio barks and visual holographic tether/aura indicators.
  - Minions receive active **Command Buffs** (e.g., +25% damage or regenerating overshields) while near the boss; eliminating designated lieutenants strips the boss's defensive buffs or triggers a vulnerability window.

---

## 8. Visual Direction, HUD & Performance Budgets

### Visual & HUD Alignment (from Reference Media)
- **Playable Character Aesthetic**: All 5 playable characters are young, beautiful women modeled in the style of `examples/Soldier.glb`, `examples/Mage.glb`, and `examples/MartialArtist.glb` (**Medic** and **Mechanic** derived from these references), wearing dark tactical cyberpunk outfits with subtle class-colored emissive accents.
- **Lighting & Atmosphere**: Dark night skybox, directional moonlight + dense local neon point/area lights, wet-asphalt low-roughness PBR reflections, volumetric/height fog, and emissive bloom.
- **HUD Layout**:
  - *Top-Left*: ECG pulse icon, numeric HP (`120/120`), white Health bar over cyan Shield bar.
  - *Top-Right*: Circular dark radar minimap with road outlines, player chevron, red enemy blips, district name, and 24h clock.
  - *Bottom-Left*: Bullet icon, current mag / reserve ammo, fire mode (`AUTO`), segmented magazine/charge bar.
  - *Bottom-Right*: White weapon silhouette, weapon designation (e.g., `RAVEN-9`), active objective with triangle alert icon.
  - *Center*: Glowing red-orange circular reticle with central dot and 4 cardinal ticks.

### Platform Quality Tiers & Targets

| Platform | Target Resolution & FPS | Max Active Debris | Shadow / Lighting Profile | Texture Cap |
| :--- | :--- | :--- | :--- | :--- |
| **Windows / Linux (High)** | 1440p @ 60+ FPS | 120 chunks | 3-cascade shadows, bloom, dense rain, wet reflections | 2048px hero / 1024px env |
| **WebAssembly / WebGPU (Medium)** | 1080p @ 60 FPS | 60 chunks | 2-cascade shadows, bloom, medium rain, roughness-based reflections | 1024px hero / 512px env (KTX2) |
| **Android (Medium/Low)** | 1080p (scaled) @ 30–60 FPS | 40 chunks | 1-cascade shadows, lightweight bloom, low rain | 1024px hero / 512px env (KTX2) |

---

## 9. Testing, Benchmarking & Soak Verification Strategy

Quality and cross-platform stability are enforced through a four-tier verification pyramid designed to run headlessly in CI and on real hardware before milestones.

### 1. Unit Tests (Fast, Pure Logic)
- **Scope**: Deterministic pure-Rust logic in every crate (`hollow_core`, `hollow_classes`, `hollow_combat`, `hollow_quests`, `hollow_destruction`):
  - XP curve math, level-up thresholds, and "+1 Ability Upgrade Point per level" invariants (including `proptest` fuzzing across Levels 1–30 and Rank 3/5 branches).
  - Weapon damage, recoil curves, headshot multipliers, armor mitigation, and cooldown timers.
  - Quest state-machine transitions, vendor pricing/inventory transactions, and save/load serialization round-trips.
  - All `.ron` data assets (`assets/data/`) validated at test time against their Rust schemas so malformed data never ships.

### 2. Integration Tests (Headless Bevy ECS & WASM)
- **Scope**: Multi-plugin gameplay scenarios executed in a headless Bevy `App` (`MinimalPlugins` + `avian3d` + domain plugins, no GPU window required):
  - **Combat & Cancel Windows**: Firing hits/tracers, 3-hit melee combo chaining, parry deflection, and shoot-to-melee cancel timing in `FixedUpdate`.
  - **Destructible Environments**: Structural HP degradation (`Intact -> Cracked -> Destroyed`), fractured debris spawning, and strict enforcement of the per-platform debris ring-buffer cap.
  - **AI & Boss Squad-Command**: Boss tactical orders (`FocusFire`, `FlankPlayer`, `ShieldWall`, `CallReinforcements`), minion aura buffs, and lieutenant-kill buff stripping.
  - **World & Dungeons**: Chunk streaming load/unload hysteresis around moving player transforms, interior doorway trigger audio/culling state changes, and Dungeon airlock enter/exit state preservation.
  - **WASM Verification (`wasm-bindgen-test`)**: Browser-headless tests verifying `IndexedDB`/`localStorage` save persistence, Bevy `Time` compatibility, and zero WASM panics.

### 3. Performance Tests & Automated Benchmarks
- **CPU Microbenchmarks (`criterion`)**:
  - Incremental `oxidized_navigation` NavMesh tile rebuild latency after wall/cover destruction (budget: `< 4 ms` per tile rebuild).
  - AI & Boss squad-command simulation tick with 50+ active enemies (budget: `< 2 ms` per `FixedUpdate` tick).
  - Debris ring-buffer churn and spatial chunk-streaming query overhead.
- **Rendered Frame-Time & Budget Benchmarks**:
  - A deterministic scripted camera flythrough + combat/destruction stress scene (`hollow_app --benchmark`) that records P50, P95, and P99 frame times, draw call counts, active entity counts, and RAM/VRAM usage via Bevy's `FrameTimeDiagnosticsPlugin` and `EntityCountDiagnosticsPlugin`, comparing results against the Section 8 quality-tier budgets.

### 4. Soak Testing (Long-Running Stability & Leak Detection)
- **Accelerated Headless Soak Tests (Nightly CI)**:
  - Runs headless `FixedUpdate` loops at maximum CPU speed to simulate **4–6 hours of continuous gameplay** in ~5–10 minutes:
    - Automated bot traversing all 5 city districts repeatedly to stress chunk streaming load/unload cycles.
    - Continuous destructible fracture/despawn waves (10,000+ debris lifecycles).
    - 100+ repeated Dungeon airlock enter/exit transitions.
    - Repeated Boss squad spawns/kills and save/load cycles.
  - **Pass Criteria**: Zero panics, bounded Bevy entity count (no leaked entities/orphaned colliders), and flat RSS memory after warmup (< 5% drift).
- **Real-Time Rendered Soak Tests (Pre-Milestone / Release)**:
  - **Desktop (Windows/Linux)**: 2–4 hour continuous rendered play/bot session verifying zero VRAM/RAM leak and stable P99 frame time.
  - **WebAssembly / WebGPU**: 1–2 hour browser tab soak test verifying bounded WASM linear memory and zero WebGPU device-lost errors.
  - **Android**: 60-minute sustained session on a mid-range physical device monitoring memory ceiling, thermal throttling stability, and frame-pacing.

### 5. Distributed Remote Linux Test Cluster
To accelerate full-workspace verification, eliminate local workstation contention during benchmarks, and run multi-hour soak suites in parallel, testing is distributed across six LAN Linux nodes reachable via passwordless `root` SSH:
- **Cluster Hosts**: `192.168.1.32`, `192.168.1.33`, `192.168.1.58`, `192.168.1.59`, `192.168.1.60`, `192.168.1.61`.
- **Workload Sharding**:
  - **Nodes `.32` & `.33` (Unit & Headless ECS Integration Shards)**: Split workspace crates (`hollow_core`, `hollow_combat`, `hollow_classes`, `hollow_destruction` vs. `hollow_world`, `hollow_ai`, `hollow_quests`, `hollow_ui`) + `clippy`/`fmt` checks in parallel.
  - **Node `.58` (Cross-Compilation & WASM/Android Checks)**: Runs `cargo check --target wasm32-unknown-unknown`, headless `wasm-pack test`, and `cargo check --target aarch64-linux-android`.
  - **Node `.59` (Isolated Performance Benchmarks)**: Dedicated host for `cargo bench --workspace` (`criterion`) to prevent noisy-neighbor CPU jitter and track latency regressions consistently.
  - **Nodes `.60` & `.61` (Parallel Headless Soak Suites)**: Run long-running `soak_*` scenarios simultaneously (e.g., `soak_city_chunk_streaming` + `soak_debris_churn` on `.60`; `soak_dungeon_transitions` + `soak_boss_squads` on `.61`).
- **Sync & Reproducibility**: All nodes pin the same compiler via `rust-toolchain.toml`, use `mold`/`lld` + `sccache`, sync source via `rsync` (excluding `target/`) into `/opt/hollow-city-ci`, and return structured test/benchmark reports to the orchestrating host.
