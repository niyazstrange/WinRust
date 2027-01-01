/// Column widths for a list `avail` px wide (`want` is never below `min`): Name keeps at least `min_name` while the
/// list has that much room and takes what the other four leave; the other four keep their current widths while
/// there is room, else shrink together toward their minimums (the header and widest value they must show). In a list
/// too narrow for that a column is there with all its text or not at all, the first of `order` first, and Name takes
/// what is left. Rounding is settled so the five widths always sum to `avail`: the list never gets a
/// horizontal scrollbar.
pub(crate) fn column_widths(avail: i32, want: [i32; 4], min: [i32; 4], min_name: i32, order: [usize; 4]) -> [i32; 5] {
    let avail = avail.max(0);
    let sum: i32 = want.iter().sum();
    let (mut name, mut room) = if avail - sum >= min_name {
        (avail - sum, sum)
    } else if avail >= min_name {
        (min_name, avail - min_name)
    } else {
        (avail, 0)
    };
    let floor: i32 = min.iter().sum();
    let rest = if room >= sum {
        want
    } else if room >= floor {
        let spare = sum - floor;
        let take = room - floor;
        let mut r = [0i32; 4];
        for k in 0..4 {
            r[k] = min[k] + ((want[k] - min[k]) * take + spare / 2) / spare;
        }
        // rounding can leave the four a pixel over (or under) their room: move that pixel to a column with room
        let mut diff = room - r.iter().sum::<i32>();
        while diff != 0 {
            let step = diff.signum();
            let Some(k) = (0..4).find(|&k| if step > 0 { r[k] < want[k] } else { r[k] > min[k] }) else { break };
            r[k] += step;
            diff -= step;
        }
        r
    } else {
        let mut r = [0i32; 4];
        for k in order {
            if min[k] <= room { r[k] = min[k]; room -= min[k]; }
        }
        name += room;
        r
    };
    [name, rest[0], rest[1], rest[2], rest[3]]
}
