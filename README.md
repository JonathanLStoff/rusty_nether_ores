# Rusty Nether Ores

Rust port of **Nether Ores** for the Horizon engine.

## Installing

Install `rusty_nether_ores` from the **Horizon Launcher** Mods browser or download the latest `.hmod` release from [`JonathanLStoff/rekkit` releases](https://github.com/JonathanLStoff/rekkit/releases/tag/rusty_nether_ores) and place it in `horizon-native-mods/`.

## Building from Source

This repository is mounted as a submodule at `mods/rusty_nether_ores` inside [`JonathanLStoff/rekkit`](https://github.com/JonathanLStoff/rekkit) (which provides the shared `rekkit_core`, `rekkit_hooks`, and `horizon` workspace crates):

```bash
git clone --recurse-submodules https://github.com/JonathanLStoff/rekkit.git
cd rekkit
make hooks-cargo MOD=rusty_nether_ores ARGS="test"
python scripts/package_hooks.py rusty_nether_ores
```

## Contributors

- **Jonathan Stoff** ([@JonathanLStoff](https://github.com/JonathanLStoff))
- **Taylor Gratzer** ([@Nickardson](https://github.com/Nickardson))

Built as part of [`JonathanLStoff/rekkit`](https://github.com/JonathanLStoff/rekkit). See [CONTRIBUTORS.md](CONTRIBUTORS.md) for full credits.

## License

Distributed under `MIT`. See [LICENSE](LICENSE).
