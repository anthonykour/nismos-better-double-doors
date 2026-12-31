# Nismo's Better Double Doors

**Build candidate 1.0.2** — Pending gameplay testing.

**Nismo6921** · v1.0.2 · Horizon Nightly 2026-12-30 (`66610a2`) · Minecraft 26.4.1

[Previous published release](https://github.com/anthonykour/nismos-better-double-doors/releases/download/v1.0.1/nismos_better_double_doors.hmod) · [Report a problem](https://github.com/anthonykour/nismos-better-double-doors/issues/new)

**Pairing starts OFF in every world.** An operator with permission level 2 or higher can use `/doubledoors on`, `/doubledoors off`, `/doubledoors status`, or `/doubledoors` to toggle. The setting applies to everyone in this world and survives restarts. With commands disabled, close the world and put `on` in `horizon-mod-data/nismos_better_double_doors/pairing.txt` inside the world save. Create the directories if necessary. Remove the file while the world is closed to reset it.

Once enabled, click either leaf of a matching pair of wooden doors to open or close both. Hold Sneak (Shift by default) to operate one door independently.

## Which doors pair?

Place two doors of the same vanilla wood type side by side, facing the same way with opposite hinges. Either half of either door works. If the doors are out of sync, the partner follows the clicked door's new state. Single doors, powered doors, copper doors and iron doors are excluded.

The host checks that the original click changed the first door before updating the second. The second block is changed directly. **Test independent locks and claim protections before using this on a shared server.** A separate permission check on the partner door is not guaranteed.

## Installation

1. Close Horizon. Put `nismos_better_double_doors.hmod` in the instance's `horizon-mods/` directory. Keep only one copy.
2. Open `horizon-mods.txt` next to `options.txt`. Add or update this line.

   ```text
   mod.nismos_better_double_doors:true
   ```

3. Restart Horizon and check **Options → Mods**. Test a pair of oak doors before and after enabling pairing.

The default Linux instance path used for development is `~/.local/share/horizon/`. The host must run the mod. Other nightlies and dedicated servers have not been verified.

## Build from source

Use the matching Horizon SDK and Rust 1.99.1. From the repository root in fish:

```fish
rustup toolchain install 1.99.1 --component rust-src --target wasm32-unknown-unknown
rustup override set 1.99.1
set sdk 66610a21ef0f07dd79a9c333f58d96a10c3b4186
cargo install --locked --git https://github.com/horizon-rust/horizon --rev $sdk cargo-horizon-mod
set -e HORIZON_SDK_BASE
cargo horizon-mod build --wasm
cargo horizon-mod fits target/horizon-mod/nismos_better_double_doors.hmod --build $sdk
```

## Multiplayer notice

Pairing is off until the host or an operator enables it for the world. Sneak to operate one door. A partner door can change without a separate claim or lock check. Test protections before multiplayer use. Some servers may disallow this feature or flag it through anti-cheat. Check the server rules before use.

## License

© 2026 Nismo6921 · [CC BY-NC-SA 4.0](LICENSE) for the original mod code and documentation. Third-party components retain their own licenses. See [NOTICE.md](NOTICE.md).
