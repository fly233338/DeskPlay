# Curling

Single-player four-stone challenge across the selected monitor's work area: launch on the left, house on the right. The invisible boundaries exclude the taskbar. Only the stones, fine house rings, short stone-count/score label and small sweeping cue are drawn. No lane outline, aiming line or power bar is shown.

Hold the waiting stone, swipe right and release. Recent pointer motion controls direction and speed. Sensitivity defaults to Low (gain 0.40); Normal uses 0.65. The upper speed limit follows the horizontal work-area span so the house remains reachable. Leftward or nearly stationary releases do not consume a stone.

While sliding, press near the small cue ahead of the current stone and scrub. Actual motion in that area grants at most 140 milliseconds of reduced resistance, refreshed by movement. Holding still does nothing. Sweeping reduces friction to 45% of normal, never adds velocity, and follows the stone's actual direction after a bounce. Losing capture or changing focus stops active sweeping.

All four work-area edges rebound with 0.82 restitution along the collision axis. Stones remain in play and can displace one another. After four deliveries settle, score each stone's centre: inner ring 3, middle 2, outer 1, outside 0. R or the global Ctrl+Alt+R starts a fresh four-stone round. The finished score remains visible until restart, with a short Ctrl+Alt+R hint. Hide rolls an unfinished delivery back; game selection starts a new session. A work-area size change fits a fresh round.

The shared circle solver handles collisions; Curling owns gesture sampling, sweeping and scoring. There is no spin, curved flight, opponent, AI or audio. Static/hidden games do not run an animation timer.

Tests cover four throws, ring scoring, rightward/leftward gestures, sensitivity values, all four rebounds, rollback and movement-dependent sweeping without acceleration. The horizontal layout was visually inspected offline. Real swipe/sweep feel remains manual acceptance.
