//! PR 18 accounting at the insertion and pruning boundaries of a retained page index.
use super::*;

fn entry(masters: usize, chunk: Weak<Vec<Arc<Shape>>>) -> Entry {
    const IDS: [u32; CHUNK] = {
        let mut ids = [0; CHUNK];
        let mut i = 0;
        while i < CHUNK {
            ids[i] = (i + 1) as u32;
            i += 1;
        }
        ids
    };
    let facts = Facts {
        lowest: 1,
        highest: masters.max(1) as u32,
        count: masters.max(1),
        ties_or_type: false,
        typed_inside: false,
        masters: IDS[..masters].into(),
        levels: 1,
        cut: false,
    };
    Entry { chunk, depth: 1, facts: Arc::new(facts) }
}

fn charge(entries: u64, table: u64) -> Charge {
    Charge { hold: Hold::new(0), entries, table }
}

#[kani::proof]
#[kani::unwind(3)]
fn page_index_master_storage_has_an_exact_monotone_price() {
    let (a, b): (usize, usize) = kani::any();
    kani::assume(a <= b && b <= CHUNK);
    let x = entry(a, Weak::new()).allocation_bytes();
    let y = entry(b, Weak::new()).allocation_bytes();
    let counts = 2 * size_of::<usize>();
    let fixed = (law_bytes(counts + size_of::<Facts>()) + law_bytes(counts + size_of::<Vec<Arc<Shape>>>())) as u64;
    let expected = |n| fixed + if n == 0 { 0 } else { law_bytes(n * size_of::<u32>()) as u64 };
    assert_eq!(x, expected(a));
    assert_eq!(y, expected(b));
    assert!(x <= y);
    assert!(a != 0 || b == 0 || x < y);
    kani::cover!((a == 0) & (b == 0), "empty master storage");
    kani::cover!((a == 0) & (b == 1) & (x < y), "first allocation");
    kani::cover!((a < b) & (x == y), "alignment plateau");
    kani::cover!(b == CHUNK, "full chunk");
}

#[kani::proof]
fn page_index_table_price_keeps_its_high_water() {
    let (a, b, prior): (usize, usize, u64) = kani::any();
    kani::assume(0 < a && a <= b);
    let mut small = charge(0, 0);
    let mut large = charge(0, 0);
    let x = small.inserted(0, 0, a);
    let y = large.inserted(0, 0, b);
    assert!(x <= y);
    let mut kept = charge(0, prior);
    assert_eq!(kept.inserted(0, 0, b), prior.max(y));
    assert_eq!(kept.inserted(0, 0, a), prior.max(y));
    assert_eq!(kept.table, prior.max(y));
    let stride = size_of::<(usize, Entry)>() + 1;
    // Calculate the bucket product in u128 before applying the target's allocation law.
    let request = u128::from(b as u64).next_power_of_two() * (stride as u128) + 32;
    assert_eq!(y, law_bytes(request.min(usize::MAX as u128) as usize) as u64);
    if b == 1 {
        assert_eq!(y, law_bytes(stride + 32) as u64);
    }
    if b > (usize::MAX / 2 + 1) {
        assert_eq!(y, usize::MAX as u64);
    }
    kani::cover!((a == 3) & (b == 7) & (x < y), "first two backing allocations");
    kani::cover!((a == 7) & (b == 8) & (x == y), "same bucket class");
    kani::cover!((a == 8) & (b == 9) & (x < y), "first larger bucket class");
    kani::cover!((b == usize::MAX) & (y == usize::MAX as u64), "power-of-two overflow saturates");
    kani::cover!((prior > y) & (kept.table == prior), "higher existing table retained");
}

#[kani::proof]
fn page_index_insert_credits_replaced_entries_and_saturates() {
    let (entries, old, new, table): (u64, u64, u64, u64) = kani::any();
    kani::assume(old <= entries);
    let mut state = charge(entries, table);
    let total = state.inserted(old, new, 1);
    let exact = u128::from(entries - old) + u128::from(new);
    let cap = u128::from(u64::MAX);
    assert_eq!(u128::from(state.entries), exact.min(cap));
    assert_eq!(u128::from(total), (exact + u128::from(state.table)).min(cap));
    kani::cover!((old == 0) & (new > 0) & (total < u64::MAX), "new entry");
    kani::cover!((old == new) & (old > 0) & (state.entries == entries), "equal-cost replacement");
    kani::cover!((old > new) & (state.entries < entries), "smaller replacement");
    kani::cover!((exact > cap) & (state.entries == u64::MAX), "entry counter saturates");
    kani::cover!((exact < cap) & (total == u64::MAX), "combined price saturates");
}

#[kani::proof]
#[kani::unwind(3)]
fn page_index_pruning_releases_only_dead_entries_and_preserves_the_table() {
    let chunk = Arc::new(Vec::<Arc<Shape>>::new());
    let alive = entry(0, Arc::downgrade(&chunk));
    let expired = Arc::new(Vec::<Arc<Shape>>::new());
    let dead = entry(1, Arc::downgrade(&expired));
    drop(expired);
    let live_bytes = alive.allocation_bytes();
    let dead_bytes = dead.allocation_bytes();
    let mut state = charge(live_bytes + dead_bytes, kani::any());
    let table = state.table;
    let dead_first: bool = kani::any();
    let order = if dead_first { [&dead, &alive] } else { [&alive, &dead] };
    for item in order {
        let live = std::ptr::eq(item, &alive);
        let before = state.entries;
        assert_eq!(item.retain_for(Some(&mut state)), live);
        assert_eq!(state.entries, if live { before } else { before - dead_bytes });
        assert_eq!(state.table, table);
    }
    assert_eq!(state.entries, live_bytes);
    kani::cover!((dead_first) & (table > 0), "dead before live");
    kani::cover!((!dead_first) & (table > 0), "live before dead");
}
