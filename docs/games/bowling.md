# Bowling

The ball and pins all use desktop icons; the existing larger ball diameter distinguishes it from the pins. Falling, rotation and hit feedback remain unchanged. Empty icon sets use simple geometric fallbacks.

Top-down ten-pin bowling over the desktop, without lane borders or a bowling-alley background. The lane and gutters exist only in the simulation. Ten cached desktop icons form one of ten challenge racks: triangle, wide triangle, diamond, diagonal, zigzag, V, twin columns, split groups, front/back groups and asymmetric groups. The round determines the layout, and every layout fits ten non-overlapping pins within the invisible lane. The blue ball is dragged backward and released to shoot upward; direction and drag distance set velocity, capped at 1200 layout units per second. Very small or non-upward shots do not consume an attempt. There is no user-controlled spin.

A match has ten rounds, each with at most two balls. Each knocked-down pin scores one, once; a first-ball clearance advances immediately. The maximum score is 100. There are no strike/spare bonuses or tenth-round bonus throws. Fallen pins are cleared after a ball settles; standing pins remain at their resulting positions. After the second ball, the next challenge rack is created. A first-ball clearance displays 全倒了！ / Strike!, and a second-ball clearance displays 补上了！ / Spare!; neither adds bonus points.

Bowling owns its 240 Hz circle simulation: ball/pin masses differ, impulses can topple pins and cause chain reactions, and downed pins still collide. Toppling requires a stronger normal impulse (70 scaled units), so grazing contacts do not topple pins as easily. Rotation and flattened sprites communicate falling without a 3D rigid-body engine. Native rendering samples cached source pixels with rotation/opacity directly, without allocating rotated images. Gutters remove the ball from play. Motion settles with friction and angular damping, with an eight-second cutoff to avoid blocking on tiny movements.

Esc hides and rolls an unfinished shot back to the pre-shot rack, preserving completed score and attempts. R or Ctrl+Alt+R starts a new match. Browsing preserves the session; Play on another game discards it; work-area dimension changes restart it. Only an in-flight shot runs the animation timer.

Tests cover ten strikes, two-ball rounds, maximum score, different-mass impulses, topple detection, gutters, timeout and interrupted-shot rollback. Native rendering and fallback layout were checked; actual drag strength and collision feel require manual playtesting.
