Example:
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3

4--9--2
|  |  |
1--6--5
|  |  |
3--8--7

(Ignore numbers, I'm just visualizing a larger grid)
4--9--2--10--11
|  |  |  |   |
4--9--2--10--11
|  |  |  |   |
4--9--2--10--11
|  |  |  |   |
4--9--2--10--11
|  |  |  |   |
4--9--2--10--11

Strategy:
1. Build adjecency list.
2. Shed border (those with < 4 connections)
2. Repeat until one element remains


7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3

adj: {
    1: [3,4,6],  (11, 20)
    2: [5,6,9],  (12, 20)
    3: [1,6,8],  (10, 22)
    4: [1,6,9],
    5: [2,6,7],
    6: [1,5,8,9],
    7: [5,6,8], *(12, 22)*
    8: [3,6,7],
    9: [2,4,6],
}

1 -> 7 routes
----------
1 -> 6 -> 8 -> 7
1 -> 6 -> 5 -> 7
1 -> 3 -> 8 -> 7
1 -> 4 -> 9 -> 2 -> 5 -> 7


4--9--2    (,) -- (,) -- (10,22)
|  |  |     |          |      |
1--6--5 -> (11,20) -- (,) -- (,)
|  |  |     |          |      |
3--8--7    (12,20) -- (,) -- (,)


axis a is either L/R or U/D
axis b is either L/R or U/D

I know where the center is.

Let 7 ~ (x, y)
(x - x1, y - y1) = Path from 1 to center
(x - x2, y - y2) = Path from 2 to center
(x - x3, y - y3) = Path from 3 to center
