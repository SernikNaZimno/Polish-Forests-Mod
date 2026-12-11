//! The groups of the animals (Java `PolishAnimal.updateHerd`, `adoptMother`, `handOverLead`, `formFile`, `members`,
//! and `entity/base/FollowHerd`).
//!
//! An animal follows a group leader (not saved, so a loaded world forms its groups anew). In the sub-seasons of the
//! winter groups a leader whose group is smaller than the winter maximum joins the nearest other group within
//! [`MERGE_WINTER`] blocks that still fits (an animal alone looks within [`LONE_WINTER`]); outside them only groups
//! within [`MERGE_SUMMER`] join, up to the summer maximum, and the members of a group larger than the season's maximum
//! leave it (the last ones by id). The young follow their mother's group. A leader that joins another group hands its
//! members over at once. A member of a higher rank (`seniority`: the oldest sow) takes the lead.
//!
//! The functions work on a slice of the loaded animals of one species near each other ([`HerdAnimal`]), standing in
//! for Java's entity lookups (`getEntity` by id, `getEntities` in a box); the slice order stands in for the level's
//! entity order where Java takes the first of equals.

use super::profile::{Range, Species};
use super::routine::{LEADER_NEAR, LEADER_REACH};
use super::world::Aabb;
use super::{AnimalId, SubSeason, Vec3};

/// Radius (blocks) within which groups join in the sub-seasons of the winter groups.
pub const MERGE_WINTER: f64 = 48.0;
/// Radius (blocks) within which an animal alone looks for a group in the sub-seasons of the winter groups.
pub const LONE_WINTER: f64 = 80.0;
/// Radius (blocks) within which groups join in the rest of the year.
pub const MERGE_SUMMER: f64 = 8.0;
/// Distance (blocks) from its leader beyond which an animal leaves its group.
pub const HERD_LOST: f64 = 96.0;
/// Radius (blocks) within which a young one without a mother finds one.
pub const ADOPT_RADIUS: f64 = 16.0;

/// An animal as the group update sees it (and changes it: `herd_leader`, `mother`, `herd_size`, `home`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HerdAnimal {
    pub id: AnimalId,
    pub pos: Vec3,
    pub alive: bool,
    pub baby: bool,
    pub no_ai: bool,
    /// Whether it lives in a group at all (the wild boar: not the adult male, [`super::wild_boar::herds`]).
    pub herds: bool,
    /// Its rank (0 for every roe deer; the boar's [`super::wild_boar::seniority`]).
    pub seniority: i32,
    /// Whether it can mother young (a grown doe or sow).
    pub can_mother: bool,
    pub herd_leader: Option<AnimalId>,
    pub mother: Option<AnimalId>,
    pub herd_size: i32,
    pub home: Option<Vec3>,
}

impl HerdAnimal {
    /// `herdId`: its leader's id, or its own when it leads itself.
    pub fn herd_id(&self) -> AnimalId {
        self.herd_leader.unwrap_or(self.id)
    }
}

fn bbox(species: Species, a: &HerdAnimal) -> Aabb {
    let (w, h) = species.size(a.baby);
    Aabb::at_feet(a.pos, w, h)
}

fn dist(a: &HerdAnimal, b: &HerdAnimal) -> f32 {
    a.pos.entity_distance(b.pos)
}

/// `getEntity(id)` of an alive animal of the species (`leader()` also needs it alive).
fn find_alive(animals: &[HerdAnimal], id: AnimalId) -> Option<usize> {
    animals.iter().position(|a| a.id == id && a.alive)
}

/// The others in the box of `animals[i]` inflated by (h, v, h), alive.
fn in_box(species: Species, animals: &[HerdAnimal], i: usize, h: f64, v: f64) -> Vec<usize> {
    let b = bbox(species, &animals[i]).inflate(h, v, h);
    (0..animals.len()).filter(|&j| j != i && animals[j].alive && bbox(species, &animals[j]).intersects(&b)).collect()
}

/// `PolishAnimal.members`: the members of the group led by `animals[leader]` near it (same leader id), ordered by id.
pub fn members(species: Species, animals: &[HerdAnimal], leader: usize) -> Vec<usize> {
    let id = animals[leader].id;
    let mut out: Vec<usize> =
        in_box(species, animals, leader, HERD_LOST, 32.0).into_iter().filter(|&j| animals[j].herd_leader == Some(id)).collect();
    out.sort_by_key(|&j| animals[j].id);
    out
}

/// `PolishAnimal.adoptMother`: a young one without a mother takes the nearest animal within [`ADOPT_RADIUS`] that can
/// mother young (with AI) and has fewer young than the profile's `maxYoung`.
pub fn adopt_mother(species: Species, animals: &mut [HerdAnimal], i: usize) {
    let near = in_box(species, animals, i, ADOPT_RADIUS + 4.0, 8.0);
    let mut best = None;
    let mut best_dist = f64::MAX;
    for &j in &near {
        let a = &animals[j];
        if !a.can_mother || a.no_ai {
            continue;
        }
        let d = dist(&animals[i], a) as f64;
        if d > ADOPT_RADIUS || d >= best_dist {
            continue;
        }
        let young = near.iter().filter(|&&k| animals[k].baby && animals[k].mother == Some(a.id)).count();
        if (young as i32) < species.profile().max_young {
            best = Some(a.id);
            best_dist = d;
        }
    }
    if best.is_some() {
        animals[i].mother = best;
    }
}

/// `PolishAnimal.updateHerd` of `animals[i]` (every [`super::rhythm::SLOW_INTERVAL`] ticks): a member re-points to
/// the leader of its leader, leaves a lost leader or a group too large for the season; a leader counts its group,
/// hands the lead to a member of a higher rank, or joins a group nearby that still fits.
pub fn update_herd(species: Species, animals: &mut [HerdAnimal], i: usize, sub: SubSeason) {
    let profile = species.profile();
    let range: Range = profile.group(sub);
    if animals[i].baby && animals[i].mother.is_none() {
        adopt_mother(species, animals, i);
    }
    if let Some(mid) = animals[i].mother {
        // A young one follows the group of its mother; grown up, it is on its own.
        let m = if animals[i].baby { animals.iter().position(|a| a.id == mid) } else { None };
        match m {
            Some(m) if animals[m].alive && dist(&animals[i], &animals[m]) as f64 <= HERD_LOST => {
                let id = animals[m].herd_id();
                animals[i].herd_leader = if id == animals[i].id { None } else { Some(id) };
            }
            _ => animals[i].mother = None,
        }
    }
    if !animals[i].herds {
        animals[i].herd_leader = None;
        animals[i].herd_size = 1;
        return;
    }
    let mut leader = animals[i].herd_leader.and_then(|id| find_alive(animals, id));
    if let Some(l) = leader {
        if let Some(next) = animals[l].herd_leader {
            // Its leader joined another group: follow that group's leader.
            animals[i].herd_leader = Some(next);
            leader = find_alive(animals, next);
        }
    }
    if animals[i].herd_leader.is_some()
        && leader.is_none_or(|l| dist(&animals[i], &animals[l]) as f64 > HERD_LOST || !animals[l].herds)
    {
        animals[i].herd_leader = None;
        leader = None;
        animals[i].home = Some(animals[i].pos);
    }
    if let Some(l) = leader {
        let ms = members(species, animals, l);
        animals[i].herd_size = ms.len() as i32 + 1;
        if !(animals[i].baby && animals[i].mother.is_some()) && animals[i].herd_size > range.max {
            // The young of a mother go where she goes; of the other members the last ones by id leave.
            let mut young = 0;
            let mut rank = 0;
            for &m in &ms {
                if animals[m].baby && animals[m].mother.is_some() {
                    young += 1;
                } else if animals[m].id < animals[i].id {
                    rank += 1;
                }
            }
            if rank >= range.max - 1 - young {
                let me = animals[i].id;
                animals[i].herd_leader = None;
                animals[i].herd_size = 1;
                animals[i].home = Some(animals[i].pos);
                // A mother takes her young along at once.
                for &m in &ms {
                    if animals[m].baby && animals[m].mother == Some(me) {
                        animals[m].herd_leader = Some(me);
                        animals[i].herd_size += 1;
                    }
                }
            }
        }
        return;
    }
    let own = members(species, animals, i);
    animals[i].herd_size = own.len() as i32 + 1;
    if hand_over_lead(animals, i, &own) {
        return;
    }
    if animals[i].herd_size >= range.max {
        return;
    }
    let size_here = animals[i].herd_size;
    let radius = if !profile.winter_groups(sub) {
        MERGE_SUMMER
    } else if size_here == 1 {
        LONE_WINTER
    } else {
        MERGE_WINTER
    };
    let mut best = None;
    let mut best_dist = f64::MAX;
    for j in in_box(species, animals, i, radius, 16.0) {
        let o = animals[j];
        if o.herd_leader.is_some() || o.baby || o.no_ai || !o.herds {
            continue;
        }
        let d = dist(&animals[i], &o) as f64;
        if d > radius || d >= best_dist {
            continue;
        }
        // The group counted now (members that came in since its leader's last update would let it overfill).
        let size = members(species, animals, j).len() as i32 + 1;
        animals[j].herd_size = size;
        let leads = size > size_here || size == size_here && o.id < animals[i].id;
        if leads && size + size_here <= range.max {
            best = Some(j);
            best_dist = d;
        }
    }
    if let Some(b) = best {
        let id = animals[b].id;
        animals[i].herd_leader = Some(id);
        for &m in &own {
            animals[m].herd_leader = Some(id);
        }
        animals[b].herd_size += size_here;
        animals[i].herd_size = animals[b].herd_size;
    }
}

/// `PolishAnimal.handOverLead`: the grown member of the highest rank (strictly above the leader's) takes the lead; the
/// group follows it at once.
fn hand_over_lead(animals: &mut [HerdAnimal], i: usize, own: &[usize]) -> bool {
    let mut best: Option<usize> = None;
    for &m in own {
        let bar = best.map_or(animals[i].seniority, |b| animals[b].seniority);
        if !animals[m].baby && !animals[m].no_ai && animals[m].seniority > bar {
            best = Some(m);
        }
    }
    let Some(b) = best else { return false };
    let id = animals[b].id;
    animals[b].herd_leader = None;
    animals[b].herd_size = animals[i].herd_size;
    animals[b].home = Some(animals[i].home.unwrap_or(animals[i].pos));
    for &m in own {
        if m != b {
            animals[m].herd_leader = Some(id);
        }
    }
    animals[i].herd_leader = Some(id);
    true
}

/// `PolishAnimal.formFile`: the members of the group `animals[leader]` leads in single file behind it, the grown ones
/// by rank (highest first), the young last; returns (member, the animal ahead of it).
pub fn form_file(species: Species, animals: &[HerdAnimal], leader: usize) -> Vec<(AnimalId, AnimalId)> {
    let mut file = members(species, animals, leader);
    file.sort_by_key(|&j| (animals[j].baby as i32, -animals[j].seniority, animals[j].id));
    let mut ahead = animals[leader].id;
    file.into_iter()
        .map(|j| {
            let pair = (animals[j].id, ahead);
            ahead = animals[j].id;
            pair
        })
        .collect()
}

// ------------------------------------------------------------------ FollowHerd

/// Speed modifier, distance at which it is close enough and distance at which it starts to follow.
pub const FILE_SPEED: f32 = 2.3;
pub const FILE_START: f32 = 2.5;
pub const FILE_CLOSE: f32 = 1.5;
pub const LEADER_SPEED: f32 = 1.1;
/// Ticks a member following in single file counts as fleeing (`markFleeing(20, false)` at the start and every tick).
pub const FILE_FLEE_MARK: i64 = 20;

/// `FollowHerd.inFile`: a member follows its group in single file while its leader flees.
pub fn in_file(leader_fleeing: Option<bool>) -> bool {
    leader_fleeing == Some(true)
}

/// `FollowHerd.wantsToFollow`: in single file, or back to a leader farther than [`LEADER_REACH`] (`leader`: whether it
/// flees and the float distance to it).
pub fn wants_to_follow(leader: Option<(bool, f32)>) -> bool {
    leader.is_some_and(|(fleeing, d)| fleeing || d > LEADER_REACH as f32)
}

/// The parameters of the follow: (speed modifier, close enough, start after) in single file or near the leader.
pub fn follow_params(in_file: bool) -> (f32, f32, f32) {
    if in_file { (FILE_SPEED, FILE_CLOSE, FILE_START) } else { (LEADER_SPEED, LEADER_NEAR as f32, LEADER_REACH as f32) }
}

/// The leader of a member as the follow sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FollowLeader {
    pub id: AnimalId,
    pub fleeing: bool,
}

/// `FollowHerd.getFollowingEntity`: whom a member follows: in single file the animal ahead of it (within twice the
/// reach), else its leader; a member in its own flight follows nobody. `ahead` is the animal ahead with its float
/// distance.
pub fn follow_target(me: AnimalId, no_ai: bool, leader: Option<FollowLeader>, ahead: Option<(AnimalId, f32)>, fleeing: bool) -> Option<AnimalId> {
    let l = leader?;
    if no_ai {
        return None;
    }
    if l.fleeing {
        return match ahead {
            Some((a, d)) if a != me && d <= (LEADER_REACH * 2) as f32 => Some(a),
            _ => Some(l.id),
        };
    }
    if fleeing { None } else { Some(l.id) }
}
