# Hotkey

Paddle-based air hockey rather than isolated penalty shots. The player drags the blue left paddle; the computer controls the red right paddle. The long play area runs horizontally across the desktop. Both defend their own goal and can strike/deflect the puck repeatedly until a goal. There is no separate goalkeeper. Only goals, paddles, puck and score are drawn over the desktop. There is no pitch border, center line or background fill; rebounds use invisible physical boundaries.

Ten scored balls form a match. The player serves first, then serves alternate independently of who scored: five serves each. The score after ten goals decides the winner, and a 5-5 draw is allowed. The player hits a stationary puck to serve. The computer waits briefly before moving its paddle through the puck. A puck moving very slowly for three seconds is reset for the same server, without consuming a ball or awarding points.

Paddles remain in their own left/right halves and have bounded speeds. Fixed 240 Hz updates sweep the puck against moving paddles, side/end boundaries and circular goal posts, resolving the earliest contact before advancing the remainder of the step. A full goal-line crossing scores once. The computer can only move its paddle: it cannot modify the puck directly. The puck's speed is bounded after impact.

Difficulty is persisted as Easy / Normal / Hard, default Normal. It changes computer reaction interval (240/140/75 ms), speed (650/900/1200 layout units per second), prediction horizon (120/250/400 ms), and sampled aiming error (50/26/10 layout units). Player speed is capped at 1400; moving-paddle hits use a stronger impulse and the puck is capped at 2200, with low drag for long, fast rallies. Difficulty changes apply on the next serve; restart uses the current setting immediately. Random error is sampled per decision, not per rendered frame. Difficulty is an initial tuning, not a measured win-rate guarantee.

Esc hides and restores the current ball to its serve state, preserving completed goals. R or Ctrl+Alt+R restarts all ten balls. Selecting another game discards the session and work-area dimension changes restart it. The timer runs during a rally, player dragging or a computer serve; waiting for a player serve is idle.

Tests cover swept contact, high-speed paddle/post reflection, computer serve, ten alternating balls and draws, stall recovery, interruption, difficulty timing, reproducible seeded decisions and speed bounds. Offline layout and native presentation are checked; AI balance and real drag responsiveness remain manual acceptance.

Hotkey is the game name in both languages (not the shortcut setting); the internal module remains goal_hockey. Rally status is omitted during play; only scores and ball count remain, with localized serve/result messages.
