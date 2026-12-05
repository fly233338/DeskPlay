# Curling

Stones use desktop icons at their collision diameter without a solid circular base. A fixed desktop icon marks the house center without participating in collisions; thin translucent rings retain the scoring boundaries.

Single-player four-stone challenge across the selected monitor's work area: launch on the left, house on the right. The invisible boundaries exclude the taskbar. Only the stones, fine house rings, stone-count/score label and small sweeping cue are drawn. No lane outline, aiming line or power bar is shown.

Hold the waiting stone, swipe right and release. Recent pointer motion controls direction and speed. Sensitivity defaults to Low (gain 0.30); Normal uses 0.50. The initial speed cap is 85% of the work-area-derived reference speed, leaving control over the initial throw. Leftward or nearly stationary releases do not consume a stone.

While sliding, hold and scrub near the marker ahead of the current stone. Valid pointer motion reduces that stone's friction to 45% for 150 ms; fresh motion renews the interval. Sweeping never adds velocity, and a stationary stone has no sweep target. Holding still, leaving the region, releasing or cancelling restores normal friction. Collisions can still transfer momentum normally.

All four work-area edges rebound with 0.82 restitution along the collision axis. Stones remain in play and can displace one another. After four deliveries settle, score each stone's centre: inner ring 3, middle 2, outer 1, outside 0. R or the global Ctrl+Alt+R starts a fresh four-stone round. The finished score remains visible until restart. Hide rolls an unfinished delivery back; game selection starts a new session. A work-area size change fits a fresh round.

The shared circle solver handles collisions; Curling owns gesture sampling, sweeping and scoring. There is no spin, curved flight, opponent, AI or audio. Static/hidden games do not run an animation timer.

Tests cover four throws, ring scoring, rightward/leftward gestures, sensitivity values, all four rebounds, rollback and movement-dependent friction reduction without added energy, unchanged direction, and immediate release/cancel. The horizontal layout was visually inspected offline. Real swipe/sweep feel remains manual acceptance.

Controls and rules are shown in the game settings page.
