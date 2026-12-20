// Script-thread-only vehicle queries and ignition for GTA VI build 1794606036.
// IDs and entity layout: ViceHook SDK, ACDevkit/vicehook, larp-support.
// GET_ENTITY_SPEED_VECTOR uses an entity plus relative flag as in Kerosene vehicles.cpp.
type Entity = [u64; 2];
const PLAYER: u64 = 0x6471F11FF69D8A77;
const EXISTS: u64 = 0xD1F0E9882BD42914;
const VEHICLE: u64 = 0xE5D157829F6B52FE;
const SEAT: u64 = 0x8F49AC9944BF22DD;
const VELOCITY: u64 = 0x95BE623A0D24F67E;
const FORWARD: u64 = 0xA44F6468DBED263F;
#[link(name = "ViceHook", kind = "raw-dylib")]
extern "C" {
    fn nativeExists(id: u64) -> i32;
    fn nativeInit(id: u64);
    fn nativePush64(value: u64);
    fn nativeCall() -> *const u64;
}

pub unsafe fn supported() -> bool {
    [PLAYER, EXISTS, VEHICLE, SEAT, VELOCITY, FORWARD]
        .iter()
        .all(|id| nativeExists(*id) != 0)
}

unsafe fn query(id: u64, args: &[u64]) -> Entity {
    nativeInit(id);
    for value in args {
        nativePush64(*value);
    }
    let p = nativeCall();
    if p.is_null() {
        return [0, 0];
    }
    [p.read_unaligned(), p.add(1).read_unaligned()]
}

unsafe fn valid(entity: Entity) -> bool {
    entity != [0, 0] && query(EXISTS, &entity)[0] as u32 != 0
}

fn vector(v: Entity) -> [f32; 3] {
    [
        f32::from_bits(v[0] as u32),
        f32::from_bits((v[0] >> 32) as u32),
        f32::from_bits(v[1] as u32),
    ]
}

pub unsafe fn driver() -> Option<(Entity, i32)> {
    let p = query(PLAYER, &[]);
    if !valid(p) {
        return None;
    }
    let v = query(VEHICLE, &[p[0], p[1], 0]);
    if !valid(v) || query(SEAT, &[v[0], v[1], u32::MAX as u64]) != p {
        return None;
    }
    let vel = vector(query(VELOCITY, &[v[0], v[1], 0]));
    let fwd = vector(query(FORWARD, &v));
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let speed = dot(vel, fwd) * 36.0; // signed tenths of km/h
    if !(0.6..1.4).contains(&dot(fwd, fwd)) || !speed.is_finite() || speed.abs() > 8000.0 {
        return None;
    }
    Some((v, speed as i32))
}
// Apply only on a stall/restart transition for the validated driver vehicle.
// Do not set a persistent auto-start lock: normal controls must work on unload.
pub unsafe fn ignition(v: Entity, on: bool) {
    const ENGINE: u64 = 0x3465D18749B305EB;
    if nativeExists(ENGINE) == 0 || !valid(v) {
        return;
    }
    nativeInit(ENGINE);
    for arg in [v[0], v[1], on as u64, 1, 0] {
        nativePush64(arg);
    }
    nativeCall();
}
