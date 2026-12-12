//! Nismo's Better Double Doors — Nismo6921
use mod_api::{self, BlockState, BlockUpdateFlags, Flow, Hooks, HostSide, LevelRef,
    RightClickBlockEvent, ServerHost, ServerTickEvent, ServerTickPhase, ServerStoppedEvent};
use std::sync::Mutex;

type Pos = [i32;3];
#[derive(Clone, Copy)]
struct Pending {
    level: LevelRef,
    clicked: Pos,
    expected: BlockState,
    partner: Pos,
    original: BlockState,
    desired: BlockState,
}

#[derive(Default)]
struct Mod { queue: Mutex<Vec<Pending>> }

fn wooden(name: &str) -> bool {
    matches!(name.strip_prefix("minecraft:").and_then(|s|s.strip_suffix("_door")),
        Some("oak"|"spruce"|"birch"|"jungle"|"acacia"|"dark_oak"|"mangrove"|
             "cherry"|"bamboo"|"crimson"|"warped"|"pale_oak"))
}

fn partner([x,y,z]: Pos, facing: &str, hinge: &str) -> Option<Pos> {
    let (dx,dz) = match facing {
        "north" => (1,0), "south" => (-1,0), "east" => (0,1), "west" => (0,-1),
        _ => return None,
    };
    let sign = match hinge { "left" => 1, "right" => -1, _ => return None };
    Some([x+sign*dx,y,z+sign*dz])
}

fn prepare(host: &dyn ServerHost, id: u128, mut pos: Pos) -> Option<Pending> {
    let p = host.player(id)?;
    if p.is_spectator(host)? || p.entity().is_shift_key_down(host)? { return None; }
    let level = p.level(host)?;
    let hit = level.block_state(host,pos)?;
    let encoded = host.block_state_string(hit)?;
    if !wooden(encoded.split_once('[')?.0) { return None; }
    match level.block_property(host,pos,"half")?.as_str() {
        "upper" => pos[1] -= 1,
        "lower" => (),
        _ => return None,
    }
    let a = level.block_state(host,pos)?;
    if a.block()!=hit.block() { return None; }
    let facing = level.block_property(host,pos,"facing")?;
    let hinge = level.block_property(host,pos,"hinge")?;
    let other = partner(pos,&facing,&hinge)?;
    let b = level.block_state(host,other)?;
    if a.block()!=b.block() { return None; }
    let new_hinge = if hinge=="left" {"right"} else {"left"};
    let change = |s: BlockState, key: &str, val: &str| -> Option<BlockState> {
        let serialized = host.block_state_string(s)?;
        let (name,props) = serialized.split_once('[')?;
        let mut changed = false;
        let mut parts = Vec::new();
        for prop in props.strip_suffix(']')?.split(',') {
            let (k,_) = prop.split_once('=')?;
            if k == key { parts.push(format!("{k}={val}")); changed=true; }
            else { parts.push(prop.to_owned()); }
        }
        if !changed { return None; }
        host.block_state_id(&format!("{name}[{}]",parts.join(",")))
    };
    let opposite = change(a,"hinge",new_hinge)?;
    let open = level.block_property(host,pos,"open")?;
    let target = match open.as_str() { "false" => "true", "true" => "false", _ => return None };
    if level.block_property(host,pos,"powered")? != "false"
        || level.block_property(host,pos,"half")? != "lower" { return None; }
    // When the partner is already in the target state, vanilla alone completes the pair.
    let desired = change(opposite,"open",target)?;
    if b == desired { return None; }
    if b != opposite { return None; }
    let expected = change(a,"open",target)?;
    for (base,state) in [(pos,a),(other,b)] {
        let [x,y,z]=base;
        if level.block_state(host,[x,y+1,z])? != change(state,"half","upper")? { return None; }
    }
    Some(Pending {level,clicked:pos,expected,partner:other,original:b,desired})
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        if let HostSide::Server(server) = host {
            if !event.cancelled {
                if let Some(job) = prepare(server,event.click.player,event.click.pos) {
                    self.queue.lock().unwrap().push(job);
                }
            }
        }
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd {world_running:true,..}) { return; }
        let jobs = std::mem::take(&mut *self.queue.lock().unwrap());
        for job in jobs {
            // Wait for vanilla to accept the click. A blocked click changes nothing.
            // Neighbor shape updates synchronize the upper half of the second door.
            if job.level.block_state(host,job.clicked)==Some(job.expected)
                && job.level.block_state(host,job.partner)==Some(job.original) {
                let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
                let _ = job.level.set_block(host,job.partner,job.desired,flags);
            }
        }
    }

    fn server_stopped(&self, _host: &mut dyn ServerHost, _event: &mut ServerStoppedEvent) {
        self.queue.lock().unwrap().clear();
    }
}
