# Curling

A single-player four-stone challenge on a transparent vertical lane. The house is above the launch point. Each stone uses a sampled desktop icon with a restrained circular base; existing images are reused when fewer than four are available.

Hold the waiting stone, swipe upward and release. Recent pointer motion determines direction and speed, with a resolution-dependent upper speed limit. A downward or stationary gesture does not consume a stone. The short line previews direction, not the final landing point.

During flight, press near the small bar ahead of the current stone and scrub back and forth. Actual motion in this area grants at most 140 milliseconds of reduced resistance, refreshed by continued movement. Holding still does nothing. Sweeping reduces friction to 45% of normal and never adds velocity. Releasing, losing capture or switching focus stops active sweeping. Existing stones can be displaced by later stones; a stone whose centre leaves the lane is removed.

After four stones stop, score each live stone's centre: inner ring 3, middle 2, outer 1, outside 0. R starts another round. Esc/Hide rolls an unfinished delivery back to its pre-throw positions and remaining stone count. Game selection starts a fresh session. A work-area size change fits a fresh round to the new area.

The shared circle solver handles equal-mass collisions; Curling owns friction, input sampling, sweeping and scoring. No spin, curling trajectory, opponent, AI, audio or additional settings are implemented. Static and hidden games do not run an animation timer.

Core validation covers four throws, ring scoring, downward rejection, interrupted-delivery rollback, sweeping distance without acceleration, and the requirement for actual pointer motion in front of the stone. The offline layout is visually inspected; real swipe/sweep feel remains manual acceptance.
