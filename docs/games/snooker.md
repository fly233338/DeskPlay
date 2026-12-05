# Snooker

Single-player desktop challenge: 15 reds, six colours and a cue ball. Desktop images are sampled randomly (up to 22), reusing a smaller sample. A small upper-right colour badge identifies each ball. The invisible table fills the selected monitor's work area, excluding the taskbar. Six dark pockets sit at the corners and the middle of the top/bottom edges; most of each circle is outside the clipped work area. There is no table outline or baulk line. The pocket circle also determines capture, with cushion openings at the edge pockets.

Drag backward from the cue ball and release. Right-click cancels. Shoot only after all balls stop. Drag gain is 6.25, capped at 700 DIP/s. Click a colour to nominate it during a colour turn (black by default).

The optional thin dashed guide scales with shot speed. Its first leg grows with launch speed up to 85% of the work-area diagonal, capped at 1800 DIP. Rolling resistance can stop a weak shot sooner. Only when that prediction reaches a collision does it show white-ball and target-ball branches, or a cushion reflection. Each branch grows with the speed remaining at impact, up to 30% of the work-area width capped at 400 DIP. Shared friction, collision impulse and cushion response determine the directions. Branches stop at the next contact or pocket and do not predict collision chains. Prediction runs only while aiming with Aim line enabled.

Reds score one, colours two through seven. Alternate red and colour, then clear yellow through black after the final red and its colour. Multiple reds on a red turn score normally. Colours are respotted before clearance.

A missed/wrong first contact, wrong pot or cue-ball pot makes the entire stroke score zero, including otherwise correct pots. By default there is no deduction. Reds stay potted; potted colours are restored and a potted cue ball returns to the baulk area. The optional Foul penalty setting enables the existing single 4–7 point deduction; it does not change respotting or award points on a foul. Negative totals are possible only with that option enabled. There are no free balls, replays, spin or referee system.

Hide rolls an unfinished stroke back to its positions and score. R starts a new rack. Switching games discards the rack. A work-area size change fits a new rack and retains score. Fixed 120 Hz physics uses equal-mass circles, damped cushions and rolling resistance. Animation stops when balls stop; the moving-object bitmap is cropped and static scenery cached separately.

Tests cover work-area layouts including portrait and ultrawide, edge-pocket entry, valid multi-red scoring, mixed-pot fouls, optional deductions, respotting/clearance, rollback, force-dependent guide length, first-impact agreement and cushion reflection. Real mouse feel and pocket difficulty remain interactive acceptance items.
