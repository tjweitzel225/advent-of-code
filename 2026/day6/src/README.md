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
