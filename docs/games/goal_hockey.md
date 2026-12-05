# Hockey

Paddle-based air hockey rather than isolated penalty shots. The player drags the left icon paddle with a thin blue cue; the computer controls the right icon paddle with a thin red cue. The long play area runs horizontally across the desktop. Both defend their own goal and can strike/deflect the puck repeatedly until a goal. There is no separate goalkeeper. Only goals, paddles, puck and score are drawn over the desktop. There is no pitch border, center line or background fill; rebounds use invisible physical boundaries.

Ten scored balls form a match. The player serves first, then serves alternate independently of who scored: five serves each. The score after ten goals decides the winner, and a 5-5 draw is allowed. The player hits a stationary puck to serve. The computer waits briefly before moving its paddle through the puck. A puck moving very slowly for three seconds is reset for the same server, without consuming a ball or awarding points.

Both paddles use five small desktop icons arranged vertically inside their 96 by 18 rounded collision bars in screen coordinates, with swept flat-face and rounded-end collision rather than circular collision. Paddles remain in their own left/right halves and have bounded speeds. Fixed 120 Hz updates sweep the puck against moving paddles, side/end boundaries and circular goal posts, resolving the earliest contact before advancing the remainder of the step. Each goal has two 36-unit icon posts; their centers are 231 units apart, providing a 195-unit clear opening. Drawing, swept post contact and full-puck goal crossing use the same post radius. A full goal-line crossing scores once. The computer can only move its paddle: it cannot modify the puck directly. The puck's speed is bounded after impact.

Difficulty is persisted as Easy / Normal / Hard, default Normal. It changes computer reaction interval (480/360/240 ms), speed (220/320/500 layout units per second), prediction horizon (0/50/120 ms), and sampled aiming error (90/65/40 layout units). Player speed is capped at 1000; moving-paddle hits use the ordinary rebound impulse and the puck is capped at 1400, with exponential drag halving free-motion speed every two seconds. Difficulty changes apply on the next serve; restart uses the current setting immediately. Random error is sampled per decision, not per rendered frame. Difficulty is an initial tuning, not a measured win-rate guarantee.

Esc hides and restores the current ball to its serve state, preserving completed goals. R or Ctrl+Alt+R restarts all ten balls. Browsing cards preserves the session; Play on another game discards it and work-area dimension changes restart it. The timer runs during a rally, player dragging or a computer serve; waiting for a player serve is idle.

Tests cover swept contact, high-speed paddle/post reflection, computer serve, ten alternating balls and draws, stall recovery, interruption, difficulty timing, reproducible seeded decisions and speed bounds. Offline layout and native presentation are checked; AI balance and real drag responsiveness remain manual acceptance.

Hockey is the game name in both languages (not the shortcut setting); the internal module remains goal_hockey. Rally status is omitted during play; only scores and ball count remain, with localized serve/result messages.

At the start of an incoming attack, AI has an 8% chance to hesitate for 250–400 ms, at most once per attack and with a three-second cooldown. The hesitation only affects paddle targeting; it never edits puck motion or score. Pausing freezes this state as well.


## Low-cost rendering

Hockey now caches one small bitmap for each paddle and the puck. The player uses the existing input window; the other two native layers are click-through and do not activate. Frames reposition those cached bitmaps instead of clearing, drawing and uploading a desktop-wide composite. Score/goal scenery is refreshed only when the score, ball, serve state, language or layout changes. Mouse movement updates the target but does not request an additional render; the existing animation timer supplies frames. Swept collision stays enabled at 120 Hz. Hide destroys the extra sprite windows and releases their surfaces.

At 2512 x 1392 physical pixels (150% DPI), the offscreen hockey_render_cost comparison moved the same three shapes along identical paths for 120 frames. Composite rendering took 1604.108 ms wall / 1.640625 s CPU; cached sprites took 242.436 ms wall / 0.125000 s CPU. Moving bitmap area fell from 1,837,056 to 18,928 pixels. Hidden two-second CPU delta was 0.000000 s at OS accounting resolution. These are native API-path measurements, not a guarantee of on-screen FPS or system-wide CPU consumption. The test also checks capture, click-through styles, restore, and destruction of extra windows.

Gameplay instructions live in the game settings page; the desktop keeps score, serve state and results only.
