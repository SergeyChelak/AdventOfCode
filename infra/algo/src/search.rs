//! Searching through states. A state is any value that can be compared and hashed: a point, a point with
//! a direction, a room with the keys collected so far. The ways out of a state are given by a function.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::ops::Add;

/// The least number of steps from the start to a state that satisfies `is_goal`, if there is a way.
///
/// `neighbors` is not asked about the goal.
pub fn bfs<S, N>(
    start: S,
    mut neighbors: impl FnMut(&S) -> N,
    mut is_goal: impl FnMut(&S) -> bool,
) -> Option<usize>
where
    S: Clone + Eq + Hash,
    N: IntoIterator<Item = S>,
{
    let mut frontier = Nearest::from_starts([start]);
    while let Some(reached) = frontier.queue.pop_front() {
        if is_goal(&reached.0) {
            return Some(reached.1);
        }
        frontier.expand(&reached, &mut neighbors);
    }
    None
}

/// The states that can be reached from the starting ones, the nearest first, each with the least number
/// of steps to it. The starting states come first, with zero steps.
///
/// `neighbors` is asked about a state only when the states after it are wanted.
pub fn reachable<S, N>(
    starts: impl IntoIterator<Item = S>,
    mut neighbors: impl FnMut(&S) -> N,
) -> impl Iterator<Item = (S, usize)>
where
    S: Clone + Eq + Hash,
    N: IntoIterator<Item = S>,
{
    let mut frontier = Nearest::from_starts(starts);
    let mut last = None;
    std::iter::from_fn(move || {
        if let Some(reached) = last.take() {
            frontier.expand(&reached, &mut neighbors);
        }
        last = frontier.queue.pop_front();
        last.clone()
    })
}

/// The least total cost of a way from the start to a state that satisfies `is_goal`, if there is a way.
/// `neighbors` gives the states next to a state, each with the cost of the step to it; it is not asked
/// about the goal.
///
/// A cost must not be negative; `Cost::default()` is the cost of going nowhere, zero for a number.
pub fn dijkstra<S, N, Cost>(
    start: S,
    mut neighbors: impl FnMut(&S) -> N,
    mut is_goal: impl FnMut(&S) -> bool,
) -> Option<Cost>
where
    S: Clone + Eq + Hash,
    N: IntoIterator<Item = (S, Cost)>,
    Cost: Copy + Ord + Add<Output = Cost> + Default,
{
    let mut frontier = Cheapest::from_starts([start]);
    while let Some(reached) = frontier.pop() {
        if is_goal(&reached.0) {
            return Some(reached.1);
        }
        frontier.expand(&reached, &mut neighbors);
    }
    None
}

/// The states that can be reached from the starting ones, the cheapest first, each with the least total
/// cost of a way to it. The starting states come first, with `Cost::default()`.
///
/// A cost must not be negative. `neighbors` is asked about a state only when the states after it are
/// wanted.
pub fn cheapest<S, N, Cost>(
    starts: impl IntoIterator<Item = S>,
    mut neighbors: impl FnMut(&S) -> N,
) -> impl Iterator<Item = (S, Cost)>
where
    S: Clone + Eq + Hash,
    N: IntoIterator<Item = (S, Cost)>,
    Cost: Copy + Ord + Add<Output = Cost> + Default,
{
    let mut frontier = Cheapest::from_starts(starts);
    let mut last = None;
    std::iter::from_fn(move || {
        if let Some(reached) = last.take() {
            frontier.expand(&reached, &mut neighbors);
        }
        last = frontier.pop();
        last.clone()
    })
}

/// The states found so far and those of them that wait to be given out, the nearest first.
struct Nearest<S> {
    seen: HashSet<S>,
    queue: VecDeque<(S, usize)>,
}

impl<S: Clone + Eq + Hash> Nearest<S> {
    fn from_starts(starts: impl IntoIterator<Item = S>) -> Self {
        let mut frontier = Self {
            seen: HashSet::new(),
            queue: VecDeque::new(),
        };
        for start in starts {
            frontier.offer(start, 0);
        }
        frontier
    }

    fn offer(&mut self, state: S, steps: usize) {
        if self.seen.insert(state.clone()) {
            self.queue.push_back((state, steps));
        }
    }

    fn expand<N>(&mut self, (state, steps): &(S, usize), neighbors: &mut impl FnMut(&S) -> N)
    where
        N: IntoIterator<Item = S>,
    {
        for next in neighbors(state) {
            self.offer(next, steps + 1);
        }
    }
}

/// The least cost found so far for every state and the states that wait to be given out, the cheapest first.
struct Cheapest<S, Cost> {
    best: HashMap<S, Cost>,
    queue: BinaryHeap<Candidate<S, Cost>>,
}

impl<S, Cost> Cheapest<S, Cost>
where
    S: Clone + Eq + Hash,
    Cost: Copy + Ord + Add<Output = Cost> + Default,
{
    fn from_starts(starts: impl IntoIterator<Item = S>) -> Self {
        let mut frontier = Self {
            best: HashMap::new(),
            queue: BinaryHeap::new(),
        };
        for start in starts {
            frontier.offer(start, Cost::default());
        }
        frontier
    }

    fn offer(&mut self, state: S, cost: Cost) {
        if self.best.get(&state).is_none_or(|known| cost < *known) {
            self.best.insert(state.clone(), cost);
            self.queue.push(Candidate { cost, state });
        }
    }

    fn pop(&mut self) -> Option<(S, Cost)> {
        loop {
            let Candidate { cost, state } = self.queue.pop()?;
            // a state is queued again every time a cheaper way to it is found: only the cheapest counts
            if self.best.get(&state) == Some(&cost) {
                return Some((state, cost));
            }
        }
    }

    fn expand<N>(&mut self, (state, cost): &(S, Cost), neighbors: &mut impl FnMut(&S) -> N)
    where
        N: IntoIterator<Item = (S, Cost)>,
    {
        for (next, step) in neighbors(state) {
            self.offer(next, *cost + step);
        }
    }
}

/// A state waiting in the queue of [`Cheapest`]; the queue gives the one with the least cost first.
struct Candidate<S, Cost> {
    cost: Cost,
    state: S,
}

impl<S, Cost: Ord> Ord for Candidate<S, Cost> {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost)
    }
}

impl<S, Cost: Ord> PartialOrd for Candidate<S, Cost> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<S, Cost: Ord> PartialEq for Candidate<S, Cost> {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost
    }
}

impl<S, Cost: Ord> Eq for Candidate<S, Cost> {}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rooms in a row, numbered from zero, with a door between the rooms `a` and `a + 1` unless it is walled up.
    fn rooms(count: u32, walled_up: u32) -> impl Fn(&u32) -> Vec<u32> {
        move |room| {
            let doors = [
                room.checked_sub(1).map(|left| (left, left)),
                Some((*room, room + 1)),
            ];
            let open = doors.into_iter().flatten();
            let open = open.filter(|(door, to)| *door != walled_up && *to < count);
            open.map(|(_, to)| to).collect()
        }
    }

    #[test]
    fn the_goal_is_not_asked_for_its_neighbors() {
        let mut asked = Vec::new();
        let next_room = |room: &u32| {
            asked.push(*room);
            [room + 1]
        };
        assert_eq!(bfs(0, next_room, |room| *room == 3), Some(3));
        assert_eq!(asked, [0, 1, 2]);

        let mut asked = Vec::new();
        let next_town = |town: &u32| {
            asked.push(*town);
            [(town + 1, 5)]
        };
        assert_eq!(cheapest([0], next_town).nth(2), Some((2, 10)));
        assert_eq!(asked, [0, 1]);
    }

    #[test]
    fn bfs_counts_the_steps_of_the_shortest_way() {
        assert_eq!(bfs(2, rooms(10, 99), |room| *room == 7), Some(5));
        assert_eq!(bfs(7, rooms(10, 99), |room| *room == 2), Some(5));
        assert_eq!(bfs(2, rooms(10, 99), |room| *room == 2), Some(0));
        assert_eq!(bfs(2, rooms(10, 4), |room| *room == 7), None);
    }

    #[test]
    fn reachable_gives_every_state_once_with_its_distance() {
        let found: Vec<_> = reachable([3, 6], rooms(8, 99)).collect();
        assert_eq!(
            found,
            [
                (3, 0),
                (6, 0),
                (2, 1),
                (4, 1),
                (5, 1),
                (7, 1),
                (1, 2),
                (0, 3)
            ]
        );
        assert_eq!(reachable([3], rooms(8, 4)).count(), 5);
    }

    /// Two ways from 0 to 3: a short expensive one through 1 and a long cheap one through 2 and 4.
    fn roads(town: &u32) -> Vec<(u32, u32)> {
        match town {
            0 => vec![(1, 10), (2, 1)],
            1 => vec![(3, 10)],
            2 => vec![(4, 2)],
            4 => vec![(3, 3), (1, 1)],
            _ => vec![],
        }
    }

    #[test]
    fn dijkstra_prefers_the_cheaper_way_to_the_shorter_one() {
        assert_eq!(dijkstra(0, roads, |town| *town == 3), Some(6));
        assert_eq!(dijkstra(0, roads, |town| *town == 1), Some(4));
        assert_eq!(dijkstra(3, roads, |town| *town == 0), None);
    }

    #[test]
    fn cheapest_gives_every_state_once_in_the_order_of_cost() {
        let found: Vec<_> = cheapest([0], roads).collect();
        assert_eq!(found, [(0, 0), (2, 1), (4, 3), (1, 4), (3, 6)]);
    }
}
