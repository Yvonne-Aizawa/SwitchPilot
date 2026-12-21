# SwitchPilot

SwitchPilot is a planned Rust desktop tool for automating Nintendo Switch games. Its first goal is to sort a Pokémon HOME Living Dex with alternate forms, preview the moves offline and verify each step on the Switch.

The shared core will handle controller input, video capture and task execution. Each game module will own its screen recognition and decisions.

## Start here

- [Roadmap](ROADMAP.md) covers the hardware-free tests through the first supervised sort.
- [Issue #1](https://github.com/Yvonne-Aizawa/SwitchPilot/issues/1) introduces the controller interface and its recording test double.

This repository currently contains planning documents only. Keep personal HOME exports, screenshots and logs out of Git. Use synthetic data for tests.
