# 2026-12-25 — Fine detail while the PC is used

Issues [15](https://github.com/juansebsol/re-pixel/issues/15) and [30](https://github.com/juansebsol/re-pixel/issues/30)
(Windows 11, GeForce RTX 3060, 12 GB): Fine detail stopped with "Parent device is lost" when the mouse was moved or
another program used the card, and in the window it stayed at 0%. The reporter sees the same with 0.5.0. This change is
for the stops; the 0% waits for a release of Burn (below).

## The cause

- **The reset.** Windows resets a card that does not let other work in within about two seconds
  ([Microsoft](https://learn.microsoft.com/windows-hardware/drivers/display/timeout-detection-and-recovery)). It fits the
  report: it happened only while the PC was used, with an NVIDIA event 153 in Windows' log. Fine detail left up to 1.6 s
  of work waiting on the card of an M5 Pro, which is faster than an RTX 3060. Nothing has been measured on an RTX 3060.
- **The 0%.** When the card is lost, wgpu panics on the thread that cubecl, Burn's GPU layer, waits for the card with.
  Everything that waits for that thread then waits forever. A card made to look lost halfway through a tile gave the
  reporter's error, and then nothing.

## The change

Where the model takes turns on the card (Windows; a Mac is unchanged):
- the transformer's layers go over 1024 of the 4096 tokens at a time, and the card finishes each piece before the next;
- the VAE's strips are finished four at a time, its 1 × 1 convolutions go in strips too, its middle attention takes 512
  positions at a time instead of 2048, and a group norm's statistics are taken row by row first;
- Remove dust and scratches and Colorize do the same, 512 tokens at a time.

A lost card is told apart from a calculation that failed: where Burn reports the loss, the message says that RePixel must
be restarted, and the next picture or model says so at once. The other models that run on the card say the same.

## Still open: the 0%

If Windows still resets the card, the window stays at 0% as before, because the wait never ends inside cubecl.

- **The fix exists.** [cubecl pull request 1778](https://github.com/tracel-ai/cubecl/pull/1778), merged on 2026-10-08,
  ends every wait when the card is lost. It is in the 0.12 test versions, not in 0.11.4, the newest stable release and
  the one RePixel uses.
- **Decision.** RePixel waits for a stable release instead of carrying a patched cubecl.
- **What to do then.** Move `burn` in `crates/upscale-burn` and `crates/upscale-diffusion` from 0.22.1 to the first
  stable version built on cubecl 0.12 (0.23, by its test versions), and `cubecl-environment` and `cubecl-wgpu` with it.
  If a cubecl 0.11 release after 0.11.4 has the fix, moving to that is enough. No change to the message is expected.
- **Tried.** With that fix added to cubecl 0.11.4 and a card made to look lost, the job ended after about a second with
  the message to restart RePixel, and the next picture and another model said the same at once.

## Measured

On an M5 Pro, with the shaders (WGSL) and the route that Windows uses.

| | Fine detail before | after | Dust and color before | after |
|---|---|---|---|---|
| Longest single calculation, first tile | 0.48 s | 0.10 s | – | – |
| The same, later tiles | 0.12 s | 0.04 s | – | – |
| Longest wait from handing work over until it is done | 1.57 s | 0.18 s | 2.02 s | 0.18 s |
| First tile | 63 s | 54 s | 147 s | 119 s |
| Each further tile | 38.7 s | 39.7 s | 106 s | 103 s |

The pictures are 54.7 dB or more from the ones before. Two runs of the old code are 55.6 to 56.1 dB apart, because Burn
chooses its kernels by timing them.

## Tests

- A tile drawn in pieces is the same, up to rounding, as one drawn whole, in both networks.
- A card lost in good order, in a process of its own, ends the tile and asks for a restart. It does not guard the endless
  wait, which only a driver that never answers causes; that was tried with a changed copy of wgpu.

## Not verified

- Nothing here has run on Windows yet, and no RTX 3060 was available. That the shorter pieces end the resets there is
  expected, not shown.
- Whether the window itself outlives a reset of the card on Windows is not known.
