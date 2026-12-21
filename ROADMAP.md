# SwitchPilot roadmap

SwitchPilot is a Rust desktop application for automating Nintendo Switch games. The first prototype will sort a Pokémon HOME Living Dex, including alternate forms. All work below is planned.

The core handles controller input, video frames and task execution. A game module interprets frames and decides which actions to request. Keep box coordinates, species data and sorting rules inside the HOME module. Start with ordinary Rust modules so a second game can reuse the core without a plugin loader.

## 1. Controller input

- [ ] Define a minimal controller interface and a recording test double. Verify button order without hardware.
- [ ] Connect [SwitchClientLib](https://github.com/Yvonne-Aizawa/SwitchClientLib) to a Pico W running [PicoSwitchController](https://github.com/Yvonne-Aizawa/PicoSwitchController). Surface connection errors and release held inputs on cancellation.
- [ ] Run a short sequence on a real Switch and compare the observed input with the recording.

## 2. Video feedback

- [ ] Evaluate capture and OCR code from [SwitchBotViewer](https://github.com/Yvonne-Aizawa/SwitchBotViewer). Display live frames in egui and replay saved frames in tests.
- [ ] Support region matching and bounded waits. Test missing, stale and unexpected frames. Add OCR where image matching is insufficient.

## 3. Task execution

- [ ] Let a task request input, wait for a screen condition and report progress. Support pause, resume and cancel.
- [ ] Verify with a simulated task that a timeout or cancellation prevents further button presses. Recheck the screen before resuming.

## 4. Pokémon HOME offline simulator

- [ ] Import local JSON from [pokemon-home-frida-exporter](https://github.com/Yvonne-Aizawa/pokemon-home-frida-exporter). Validate physical box and slot positions, duplicate IDs and conflicting records. Use synthetic fixtures in Git.
- [ ] Define a National Dex layout with form slots, gaps for missing entries, duplicate storage, locked boxes and optional shiny separation. Flag ambiguous forms for review.
- [ ] Simulate moves and show the final layout, move count and box changes. Check that every ID occurs exactly once, locked slots stay unchanged and a second run requires zero moves.

## 5. First supervised HOME sort

- [ ] Verify cursor modes, box navigation and occupied-slot swaps on hardware before using them in the planner.
- [ ] Compare the starting screen with the plan. Preview the affected slots and require an explicit start.
- [ ] Move a small set between two test boxes. Verify box, cursor and selection state before continuing. Stop on mismatch. Never release Pokémon.
- [ ] Compare a fresh export with the simulated result. Expand the range only after the two-box test passes.

## 6. Recovery and route optimization

- [ ] Save checkpoints after verified moves with an empty hand. Simulate a missed input and a lost video feed. Require reconciliation before continuing from a checkpoint.
- [ ] Compare a baseline route with swap cycles and shorter travel between boxes on the same synthetic collection. Measure box changes, button presses and elapsed time. Require identical target layouts.
- [ ] Test incremental sorting with new arrivals and an otherwise sorted collection.

## 7. After the HOME prototype

- [ ] Add a second game module to validate the shared interfaces.
- [ ] Evaluate macro recording, Lua scripting and additional controller backends based on concrete tasks.
