# Slingshot

Replaces Bowling in the six-game launcher. Pull the left bird icon backward and release; a short dotted arc previews flight. Each level has three birds and three to five pigs. Clear all pigs to win; otherwise finish after the third bird and motion settle. Click the result or the outlined launch point to continue, or press R to generate another level.

Each level randomly selects a single tower, bridged twin towers, stairs or a gate, its position and height, and a desktop icon for each role. The tower center is at least 560 scaled units from the bird, with up to 180 additional random units (screen bounds permitting). Bird height varies from 90 to 210 scaled units above the floor. The launch gain is 7.5 to keep the longer shots reachable. Extra pigs sit outside the supports on both sides. Pigs carry a green badge; a small icon sample reuses images with role-colour badges. Buildings use repeated icons rather than stretched artwork. No real desktop item moves. The initial structures settle without damage before entering an idle state.

Game-local 240 Hz physics uses gravity, circles for birds/pigs and rotating rectangles for blocks. SAT contacts, normal/friction impulses and positional correction allow towers to topple. Pigs disappear after a sufficiently strong contact; blocks remain physical debris. Contact passes use stack storage rather than allocating per pair. Templates stay within launch range and work-area bounds. A quiet half-second ends motion; a ten-second shot limit also settles lingering debris. No simulation timer runs while waiting or after a result.

Pause keeps state. Hide rolls an unfinished shot back to its pre-launch bodies, remaining birds and score. Resize starts a new level. Instructions and shared shortcuts live in the bilingual settings page; the desktop displays only remaining birds, pigs and a brief result.

A representative regression covers initial template stability, three-shot settlement and interruption rollback. Real aiming feel and collapse difficulty remain manual tuning items.
