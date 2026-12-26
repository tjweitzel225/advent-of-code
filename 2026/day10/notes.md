###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

Part 2
------
Facts: 
    - We already know the fewest *serial* moves it will take. Call that M.
    - If the paths are *completely* equivalent, we use M / N moves, where N is the number of robots.
    - Whenever we can overlap moves, that saves us instructions.
    - We can overlap moves when
        a) Robots want to take the same next move.
            or
        b) The next move on a robot would be a no-op. I.e., the robot moves into a wall.
            or
        c) A sequence of moves collapses into a no-op. I.e. DDUU... is this ever relevant/useful...?

Strategy:
    Most efficiency when bots are synchronized.
    One approach: synchronize them, then solve the 1-bot problem.
    How do we synchronize?

Lets look at this maze for example...
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
"Serial" paths:
Bot 1: DDDDRRRR
Bot 2: RRRRDDDD
Bot 3: DDDDRRUURRDD
Part 1 assigned this as 8 + 8 + 12 = 28.

Part 2, one solution is RRRRDLLLLDDDDRRUURRDD; 21.
In the following, lowercase means the op did nothing due to a wall.
Bot 1: rrrrDllllDDDdRRuuRRdd
Bot 2: RRRRDllllDDDdrrUUrrDD (note that the final UU and DD "cancel" in that they bring the bot out of S and back.)
Bot 3: RRRRdLLLLDDDDRRUURRDD
Compare:
    1.  DDDDRRRR
        rrrrDllllDDDdRRuuRRdd ("padded" by no-ops in order to satisfy the path)
    2.  RRRRDDDD
        RRRRDllllDDDdrrUUrrDD (padded by no-ops *and* a canceling sequence UUDD)
    3.  DDDDRRUURRDD
        RRRRdLLLLDDDDRRUURRDD (Almost no padding. Only one.)

Side-thought: The "appended" serial paths: DDDDRRRR RRRRDDDD DDDDRRUURRDD
One way to reduce this is to dedup... but it's unclear how to do this.

Summarize implied plan from the problem statement...
1. Get Bot 2 to the right and down, "saving" its progress by wedging it between walls.
2. Move Bot 3 back over to the left. Other two bots are frozen by the walls.
3. All bots make progress moving down.
4. Bot 2 hits the shelter. Bots 1 and 3 move right, but bot 2 is frozen by wall.
5. Move bot 3 over the final hump by doing UURRDD. The UUDD is canceled out for bot 2, and no-ops for bot 1.
How do we systematize this, though?

A question in the back of my mind...
How do we know to start by moving right and getting Bot 2 "on its way"? 
    I guess intuitively, it's because the other options don't make any sense!
    L and U do nothing for any bot. D heads down a dead-end for Bot 2.
    It will need U's to climb back out. 
    But wait... this is actually analagous to what happens in the example to Bot 3, when we start moving right.
    We pay a penalty in the form of four Ls to undo this.
    What's the difference between the two cases? Well, we're still "making progress" towards
    the objective in the sense that going if we started by going down, we'd have to cancel out with Us
    AND eventually place more Ds.
    With the "start right" move, we make progress towards the objective no matter 

New idea: keep track of the "total" distance to the goals. At each step, take the greedy approach.
I.e. Figure out which step decreases the "total" distance the most.
Let's run through the example with this idea to confirm.

Start:
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

Total distance: 8 + 8 + 12 = 28.
Enumerate the options:
    L) No-op. New total = 28.
    U) No-op. New total = 28.
    D) Progress on Bot 1. Anti-progress on Bot 2. Progress on Bot 3. 
            (8, 8, 12) -> (7, 9, 11) => New total = 27.
    R) No-op on Bot 1. Progress on Bot 2. Anti-progress on Bot 3. 
            (8, 8, 12) -> (8, 7, 13) => New total = 27.
Okay... Our idea needs a way to tiebreak.
From above, how did we decide? Well, by looking at the "global" grid, I can tell intuitively that we get more
overlapping moves by going to the right... but again, what systematizes this idea?
Do I apply an extra penalty to going down to account for the "global" information, as opposed to being locally greedy?

Let's analyze the example in terms of total distances.
Initial state:
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
(8, 8, 12) => 28

After instruction 1 (right):
###################
#@#...#.@...#.@...#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
(8, 7, 13) => 28


After instruction 2 (right):
###################
#@#...#..@..#..@..#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
(8, 6, 14) => 28

After instruction 3 (right):
###################
#@#...#...@.#...@.#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
(8, 5, 15) => 28

After instruction 4 (right):
###################
#@#...#....@#....@#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
(8, 4, 16) => 28

After instruction 5 (down):
###################
#.#...#.....#....@#
#@#.#.#.###@#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
(7, 3, 16) => 26

After instruction 6 (left):
###################
#.#...#.....#...@.#
#@#.#.#.###@#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
(7, 3, 15) => 25

After instruction 7 (left):
###################
#.#...#.....#..@..#
#@#.#.#.###@#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
(7, 3, 14) => 24

After instruction 8 (left):
###################
#.#...#.....#.@...#
#@#.#.#.###@#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
(7, 3, 13) => 23

After instruction 9 (left):
###################
#.#...#.....#@....#
#@#.#.#.###@#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
(7, 3, 12) => 22

After instruction 10 (down):
###################
#.#...#.....#.....#
#.#.#.#.###.#@#####
#@..#.#.#.#@#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
(6, 2, 11) => 19

After instruction 11 (down):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#@#...#
#@#####.#.#@#.#.#.#
#....S#...#S#...#S#
###################
(5, 1, 10) => 16

After instruction 12 (down):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#@#.#.#
#@...S#...#@#...#S#
###################
(4, 0, 9) => 13

After instruction 13 (down):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#@...S#...#@#@..#S#
###################
(4, 0, 8) => 12

After instruction 14 (right):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#.@..S#...#@#.@.#S#
###################
(3, 0, 7) => 10

After instruction 15 (right):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#..@.S#...#@#..@#S#
###################
(2, 0, 6) => 8

After instruction 16 (up):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#@#.#@#.#
#..@.S#...#S#...#S#
###################
(2, 1, 5) => 8

After instruction 17 (up):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#@#.#@..#
#.#####.#.#.#.#.#.#
#..@.S#...#S#...#S#
###################
(2, 2, 4) => 8

After instruction 18 (right):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#@#.#.@.#
#.#####.#.#.#.#.#.#
#...@S#...#S#...#S#
###################
(1, 2, 3) => 6

After instruction 19 (right):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#@#.#..@#
#.#####.#.#.#.#.#.#
#....@#...#S#...#S#
###################
(0, 2, 2) => 4

After instruction 20 (down):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#@#.#.#@#
#....@#...#S#...#S#
###################
(0, 1, 1) => 2

After instruction 21 (down):
###################
#.#...#.....#.....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....@#...#@#...#@#
###################
(0, 0, 0) => 0

Notes: 
    - The locally greedy algorithm will NOT work. For example, during the Left moves,
      the greedy algorithm would have prescribed Down.
    - The total distance only decreases or stays the same. It never increases.

