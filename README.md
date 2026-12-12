# cw-decomp

Decompilation of Cube World Alpha, the July 23, 2013 build, and its port to Rust with a
Vulkan renderer for x86_64 Windows, x86_64 Linux, and aarch64 macOS.

Requires a copy of the game to function.

## AI use notice

This project was almost entirely built with the use of LLMs. As a result, it's licensed
under the [PolyForm Noncommercial License 1.0.0](LICENSE): free to use, study, and modify
for any noncommercial purpose, but not licensed for commercial use.

The code quality is frankly terrible. It looks like what it is: ported pseudocode. Your
LLM should still be able to make sense of what is happening where if you want to change
things about the game or learn about how Cube World works (with one hideous layer of indirection).

## Compatibility

This project aims to be a very faithful port of the last Alpha build, with many known
quirks and problems being ported straight in.

You can expect it to play similarly to the alpha build but with fewer rendering or
software gimmicks. It also targets Linux and macOS (via Metal) for better platform support.

As a result, a `cw-client` can be played against the source `Server.exe` or vice versa,
a `Cube.exe` client connecting to a `cw-server` instance.

## Usage

To run either the client or the server, obtain their executable:

```
cargo build -p cw-client --release
cargo build -p cw-server --release
```

Then, create `game/` in the working directory where you'll run the game and paste in
the original alpha build from July 23, 2013. The port uses the same asset files from
the original. Alternatively, specify `CW_GAME_DIR` to point at where you have the
alpha installed.

Then, simply run either executable. To change the port or seed on the server, use the
`--port` and `--seed` flags passed to the server executable.

The expedition [dungeon field guide](DUNGEONS.md) lists all 72 layouts, their recommended levels and playtest seeds. It includes spoilers for undiscovered landmarks.

## Combat playtest

Run `cargo run --release -p cw-client`, enter a single-player world and find a patch of open ground.
Press **Enter**, type a command and press **Enter** again. Use a regular character to judge the damage and timing.

| Command | What to try |
| --- | --- |
| `/fight 1` | Three wolves take turns lunging. Kill two and the survivor switches to ordinary wolf attacks. |
| `/fight 2` | The ogre mixes ordinary swings, variable warrior charges and Cyclone. Practice brings the first spin forward. Longer charges hit harder. |
| `/fight 3` | Kill the slime with a wide attack. Its two offspring ignore hits for their first 0.6 seconds and never split again. |
| `/fight 4` | Goblins with their original AI. |
| `/fight 5` | Step out of the purple circle within 0.9 seconds. Kill two of the three followers and watch for rings rising around the necromancer. Deal damage during the 2.4-second cast to stop the summon. |
| `/fight 6` | Human soldiers with their original AI. |
| `/fight 7` | Orcs with their original AI. |
| `/fight 8` | Briarback, a forest crab with a hollow tree stump for a shell. Also available through `/fight briarback`. |
| `/fight 9` | Cinderhorn. Bait a charge into a wall to stun the ram. In the open, watch for a rear kick or headbutt, then get clear of the burning trail. |
| `/fight 10` | Glasswing. Weave through three crystal shards. Stay directly in front when the wings spread, then sidestep when the moth folds its wings to dive. |
| `/fight 11` | Miregulp. Sidestep the tongue. Within 5.25 blocks the frog follows you into a bite. Roll as its jaws snap shut. Farther away it spits. Keep moving when it crouches to avoid the landing. |
| `/fight 12` | Bellwarden. Move twice to dodge the fists and cross the expanding ring. Hit the bell during its 0.7-second turquoise glow to interrupt the echo and stun it. |
| `/fight clear` | Remove the current practice group and its active shots. |

You can switch straight to another group or repeat a command. The new enemies match your level.
If placement fails, the current group stays in place. Try a more open spot.
Practice uses live combat. You can die and any items you use are consumed.
Practice kills, slime offspring and raised undead grant no loot, XP or quest progress.

The changes to existing species also apply in the world. Bosses and pets keep their own AI.
Undead groups can field a hooded necromancer. With at most one surviving follower,
he tries to summon a single skeleton or zombie. Success and interruption both trigger
a 12-second cooldown. Each caster counts only his own followers.
For the focused checks, run `cargo test -p cw-sim --lib encounters::`.

### Briarback

Fights 8–12 are exclusive to practice while they are being tuned. Try them on open, level ground.
Read their movements for attack cues. These five fights have no warning markers on the ground.
Miregulp’s bite and Briarback’s second claw track you once they start. Only a roll timed to the hit will dodge them. Jumping and guarding both leave you exposed.
You can also use `/fight` followed by the creature's name in lowercase.

1. **Seed bombs.** The stump launches three fruits towards your position. Each explodes on impact. The landing spots are safe again immediately afterwards.
2. **Pincers.** Briarback scuttles in, winds up and sweeps. Get beyond 5.8 blocks before the second claw rises to skip it. Once it rises, roll as it closes.
3. **Stump Slam.** When both claws rise, jump just before they land or leave the nine-block radius. Rolling inside that radius still leaves you vulnerable. The crab then slumps for 1.9 seconds while the fruit grows back.

## Future goals

This project, `cw-decomp`, is one of two of a larger Cube World-related undertaking.
This project will remain a faithful port of the alpha build to Rust, complete with all
of its quirks, but work is underway on a fork of this project with a modernized engine,
many bug fixes and balancing changes, and more game features. Essentially a spiritual
continuation of the original Cube World that my 10 year old self would have enjoyed.

## License

This project is licensed under [PolyForm Noncommercial License 1.0.0](LICENSE).
It must not be used in any commercial contexts.
