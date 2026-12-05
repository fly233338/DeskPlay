# Tetris

A 12 by 20 logical grid over the unchanged desktop wallpaper. There is no board fill, grid, border or corner cue: only score, next piece and a short control hint. Each tetromino uses one cached desktop icon for all four cells; seven colored geometric fallbacks work without icons. Seven-bag randomization supplies the seven tetrominoes.

Left/right move with a 180 ms initial repeat delay and 55 ms repeats. Up rotates clockwise, trying horizontal offsets 0, -1, +1, -2, +2; Down soft-drops and Space hard-drops. Landing gives 400 ms to adjust, with at most eight grounded movement/rotation resets. There is no hold, ghost piece or full SRS. Clearing 1/2/3/4 rows gives 100/300/500/800 times the current level; every ten lines advances the level. Gravity starts at 750 ms per cell, multiplies by 0.82 per level, and bottoms out at 80 ms. A full horizontal row clears regardless of icon identity. Completed rows brighten for 120 ms, then collapse with fading fragments and a brief line-count/points message. Input during the short clear phase is discarded, never buffered into the next piece. A blocked spawn ends the game.

Only the active Tetris window receives game keys, and OS key repeats are ignored in favor of game timing. Losing focus clears held keys and pauses. Returning to the desktop requests game focus without taking focus from settings or another app; clicking a block also resumes. Esc hides while preserving the board. R or Ctrl+Alt+R restarts. Browsing game cards preserves the session; Play on another game discards it; changing work-area dimensions starts a fresh game. Paused/hidden/finished states stop ticking once feedback is complete.

Tests cover bag membership, boundaries, rejected rotation, four-row scoring, lock delay, hard-drop edge triggering, top-out, and focus cancellation. Offline layout and native keyboard routing are checked. Real keyboard feel and mixed-DPI interaction remain manual acceptance.

The display name is Tetris in both languages; the internal module remains blocks. All hints and scores follow the application language.
