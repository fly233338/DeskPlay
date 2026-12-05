# Snooker

Single-player desktop challenge: 15 reds, six colours and a cue ball. Desktop images are sampled randomly (up to 22); a smaller sample is reused. The small upper-right badge identifies each ball. The work area contains a transparent 2:1 table, cushions and six pockets; no real desktop item is moved.

Drag backward from the cue ball and release to shoot. Right-click cancels. Only shoot after all balls stop. The short cue guide stops at first contact. Click a colour to nominate it during a colour turn (black is the default).

Reds score one point, colours two through seven. Alternate red and colour; after the final red and its colour, clear yellow through black. Colours are respotted before clearance. A missed first contact, wrong first contact, wrong pot or cue-ball pot incurs one deduction of at least four points, or the highest relevant colour value. A foul stroke earns no points. Scores may be negative. This is deliberately a solo scoring variant, without free balls, replays, spin or a referee system.

Hide rolls back an unfinished stroke, including score and positions. Resume continues from that snapshot. R starts a new rack. Switching games discards the rack. A work-area size change starts a newly fitted rack and retains the score.

Physics uses fixed 120 Hz steps, equal-mass circle impulses, damped cushions and constant rolling resistance. Animation stops when all balls stop. Rendering reuses a cropped layered bitmap for the moving objects, with a separately cached static table and score.

Validation: core rack separation, collision momentum, friction, red/colour scoring, foul deduction, clearance, pocket detection and interrupted-stroke rollback tests pass. Real mouse play and subjective pocket difficulty still require interactive acceptance.
