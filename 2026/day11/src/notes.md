Part 2
------
Part 1 was straightforward... let's look at part 2 to understand their example.
Given the following instructions... what initial values for acc is the result 2026?

```
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
```
Is there a way to construct an inverse for the function?
Let's look at this one step at a time.

We have 6 total functions that correspond to an instruction.
One thing to note before getting too far ahead of ourselves -- we know that the solution to this puzzle is
```
412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447,
448, 449, 450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477,
478, 481, 486, 489, 490, 495, 496, 497, 498, 503, 504, 507
```
I.e. there is no inverse, due to the conditionals.
There is a unique function going forward, but not backwards.
Is there a way to constrain the domain of this function? 
If we could narrow it down to a range, we can check each candidate.

Let's try plotting a range, and look for patterns.
The result shows that there's seemingly a range that is linearly down,
a range that is linearly up, and a middle region where things bounce.

Let's write down the equations.

x1 = x0 + 48 if x0 < 460
x2 = 1538 - x1
x3 = 2109 - x2 if x2 > 1055
x4 = x3 + 513
x5 = x4 + -8 if x4 > 1554
x6 = 3937 - x5
x7 = 4773 - x6 if x6 > 2385
x8 = x7 + 1 if x7 > 2380
x9 = 4765 - x8 if x8 < 2382
x10 = x9 + -1 if x9 < 2384
x11 = 4769 - x10 if x10 < 2385
x12 = x11 + -359

We want to solve for x0 such that x12 = 2026.

Let's propagate backwards.

2026 = x11 - 359 => x11 = 2385

2385 = 4769 - x10 if x10 < 2385 = {
            x10         | x10 >= 2385,
            4769 - x10  | x10 < 2385
}
to solve here, we have to consider each branch.
From branch one, we get x10 = 2385 as a solution. From branch two, we get x10 = 4769 - 2385 = 2384 as a solution.
x10 = {2385, 2384}.
We have x11 = 2385, x10 = {2384, 2385}
Let's do one more to think through propagating this upwards.
For each solution of x10, we have to solve each branch of the x9 equation.
Suppose x10 = 2385. Then 
    2385 = {
        x9 - 1 | x9 < 2384
            x9 | x9 >= 2384
    }
    yields only x9 = {2385} from the second branch. 
    The first branch has no solutions (2386 = x9 obviously has no solutions on domain < 2384)
Suppose x10 = 2384. Then,
    2384 = {
        x9 - 1 | x9 < 2384
            x9 | x9 >= 2384
    }
    yields x9 = {2384} as a solution.  Like before, the first branch gives no solutions (2385 = x9 | x9 < 2384)
In total, all valid solutions for x9 are then {2384, 2385}.

Writing out this algorithm for posterity/reference...
    - Assume final acc == 2026.
    - Iterate instructions backwards.
    - To propagate solutions,
        - For each candidate LHS solution in the previous solution set, solve each RHS branch.
        - To solve each branch,
            - Apply the inverse operation to solve for x_{n-1}.
            - Consider whether it falls in the branch's domain.
            - If so, add it to the solution set.
        - Pass the surviving solutions to the next stage.
        - Yield the final solution set.

Update:
-------
I've implemented that solution.
It worked great on the example input, but was overwhelmed on the full solution.
The solution sets simply become too large.
We need to come up with a solution that doesn't store all the solutions.
How can we get away with tracking the number of solutions, without storing *each* solution?
We're going to need to think in terms of ranges to not duplicate things.

Let's take another crack.
We want to solve for x0 such that x12 = 2026.

2026 = x11 - 359.

Instead of enumerating each solution, we'll have to think in terms of what *ranges* contain valid solutions.
The ranges will be inclusive.

There's no `if`, so apply the inverse to the start and end of the ranges to shift them all.
The first range is the base case  [2026..2027].
Then, we shift the range 2026 + 359 -> [2385..2385].

Next instruction, this time there's an if.
2385 = 4769 - x10 if x10 < 2385 = {
            x10         | x10 >= 2385,
            4769 - x10  | x10  < 2385,
}
Our goal is to go through our list of valid ranges and narrow them.
First, if we apply the inverse,
    4769 - start = 4769 - 2385 = 2384
    4769 - end =   4769 - 2385 = 2384
our range becomes [ 2384..2384 ].

We then filter according to the condition.
In this case, 2384 < 2385, so we keep this range.

If we *don't* apply the inverse, then we keep the ranges untouched and filter based on the condition:
[2385..2385] >= 2385?. All points in the range work, so we don't have to do anything.

Our valid ranges are [2384..2384, 2385..2385]. Because ranges[0].end == ranges[1].start + 1, we can merge.
So far: [2384..2385]

Let's do the next instruction or two, to get to something nontrivial.
x10 = {
    x9 - 1 | x9 < 2384
        x9 | x9 >= 2384
}
Branch 1 gives
    start: 2384 -> 2385
    end:   2385 -> 2386
    The condition filters out the whole range: []
Branch 2 gives
    [2834..2385] passes through the filter unharmed.
So far: [2384..2385]

Next.
acc = 4765 - acc if acc < 2382
Branch w/ inverse: 
    start: 2384 -> 2381.
    end:   2385 -> 2380.
    Subtracting will have us flip end and start.
    So, we've got [2380..2381]. Filter passes.
Branch w/o inverse:
    [2384..2385] is passes the filter >= 2382
Finally, something interesting.
We have two ranges to keep track of.
So far: [2380..2381, 2384..2385].


Next.
acc = acc + 1 if acc > 2380
2384 = acc + 1 if acc > 2380 => 2383 O
2385 = acc + 1 if acc > 2380 => 2384 O
2381 = acc + 1 if acc > 2380 => 2380 X
2380 = acc + 1 if acc > 2380 => 2379 X
passthru (cond: acc <= 2380)
2384 X
2385 X
2381 X
2380 O

Branch w/ inverse: 
    range 0:
        start: 2380 -> 2379.
        end:   2381 -> 2380.
    range 1:
        start: 2384 -> 2383.
        end:   2385 -> 2384.
    mapped ranges: [2379..2380, 2383..2384]
    The filter kills the first range (why? It's a GreaterThan and our end < 2380).
    [2383..2384] survives.
Branch w/o inverse:
    range 0:
        [2380..2381]... Something interesting again! The cutoff lies in our range.
        Because we're in the other branch, our condition is x <= 2380.
        Our situation is (start == cutoff && end > cutoff)
        Because end > cutoff and this is a <=, the cutoff is our new end.
        [2380..2380]
    range 1:
        [2384..2385] is killed by the filter.
[2380..2380, 2383..2384]

Next.
acc = 4773 - acc if acc > 2385
Branch w/ inverse (acc > 2385):
    range 0:
        [2380..2380] -> [2393..2393] passes.
    range 1:
        [2383..2384] -> [2389..2390] passes.
Branch w/o inverse (acc <= 2385):
    range 0:
        [2380..2380] passes.
    range 1:
        [2383..2384] passes.
We have all these ranges [
    2380..2380,
    2383..2384,
    2389..2390,
    2393..2393
]

Let's summarize in pseudocode and get this done.
    - maintain a Vec of ranges initialized to [2026..2026]
    - walk instructions backwards:
        - Conditional is None? Map ranges.
        - Conditional isn't None? Two branches:
            - Branch where we apply the inverse
                - Apply the inverse to the range. (Remember to flip the end for Subtract)
                - Filter based on condition.
            - Branch where it doesn't: 
                - Filter based on the inverse of the condition.
        - Merge overlapping ranges.

We need three primary operations:
    - Map a range
    - Filter a range
    - Merge ranges
