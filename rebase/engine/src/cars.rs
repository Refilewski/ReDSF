//! All cars from Install/dngvehicles.sp: shapes, materials, paints, wheels and handling data.
//! Rewritten from driversf-forza (MIT, Copyright (c) 2026 xob0t): formats/{vehicles,vehicle_mesh,upvh,vo3d}.py, convert/paint.py, convert/forza2dsf/wheels.py (rest height)
//! and the "physical" scene of game/car_render.py, plus our former exporter. `check_data.py` compares every car with those programs.
//! A car is three entries of the archive: 0 the full one (textures, paints, wheels, handling; its shape is for damage), 1 the interior, 2 the clean exterior drawn here.
use crate::{data::Drive, math::{add, clamp, cross, dot, len, matrix, mulk, norm, sub, M4, V3}, pack::*};
use std::{collections::{BTreeMap, HashMap, HashSet}, path::Path};

const fn id(b: [u8; 8]) -> Uid { u64::from_le_bytes(b) }
const PAINT: [Uid; 2] = [id([0x00, 0x12, 0x83, 0x35, 0x8a, 0xfd, 0x10, 0x27]), id([0x10, 0x12, 0x2b, 0x96, 0x53, 0xb1, 0x4e, 0x2a])];
const GLASS: [Uid; 3] = [id([0x00, 0x12, 0x83, 0x36, 0x9a, 0xfd, 0x10, 0x27]), id([0x10, 0x12, 0x2b, 0x99, 0x53, 0xb1, 0x4e, 0x2a]), id([0x00, 0x12, 0xcc, 0x85, 0x76, 0x95, 0x34, 0x29])]; // the last one: windows seen from inside
const TRIM: [Uid; 2] = [id([0x00, 0x12, 0x83, 0x3b, 0x12, 0xfe, 0x10, 0x27]), id([0x10, 0x12, 0x2b, 0x97, 0x53, 0xb1, 0x4e, 0x2a])];
const TYRE: [Uid; 2] = [id([0x00, 0x12, 0x83, 0x37, 0xb2, 0xfd, 0x10, 0x27]), id([0x10, 0x12, 0x2b, 0x9b, 0x53, 0xb1, 0x4e, 0x2a])];
const CHROME: [Uid; 2] = [id([0xa0, 0x12, 0xf0, 0x13, 0x06, 0xd5, 0x7a, 0x2a]), id([0x00, 0x12, 0x83, 0x38, 0xd7, 0xfd, 0x10, 0x27])];

/// Where dirt gathers on the panels, in alpha; laid out as the next sheet
const GRIME: Uid = id([0x00, 0x12, 0x51, 0x56, 0x0b, 0x05, 0xe5, 0x28]);
/// Bent metal in the colours, a mask of scratches in alpha (driversf-forza, research/damage.md)
const SCRATCHES: Uid = id([0x00, 0x12, 0x2b, 0x6d, 0xb3, 0xfa, 0x12, 0x27]);

/// Handling values the game uses when a car leaves them out (Driver.exe, FUN_0088AC20). 239, 594 and 604 are whole numbers in the same four bytes.
const DEFAULTS: &str = "0:1700 1:1000 2:770 3:0.3 4:0 13:15 14:0.005 15:6200 16:12500 17:3200 18:500 24:10 25:0 26:1 30:0.2 32:0 36:1 37:0.76 38:0 39:0 40:2383 41:12000 42:13000 138:1 139:1.79 140:-17 141:-17 160:160 161:30 \
    162:50 163:70 166:0.9 183:0.9 184:0.7 185:0.85 186:0.95 187:50 188:0.2 189:1 190:30.9999 239:1 254:0.75 255:0.85 256:0.95 257:0.9 258:0.7 259:0.5 275:-0.35 276:0.38 277:0.52 278:0.66 279:0.81 280:0.95 \
    281:1 282:6 292:-1 298:35 299:1 300:0 301:1.05 302:6.7 303:0 304:0.2 305:-2 306:-1 307:1.5 308:60 309:105 310:0 311:75 312:0.14 313:-0.06 314:3 315:0 316:0 317:0 318:0.13 319:-2 320:1 321:30 322:3 \
    323:-5 324:0 325:5 326:15 327:0 328:0.48 329:-0.75 330:0.5 331:0.7 332:0.5 333:1 334:0.7 335:0.2 336:3 337:0 338:0.6 339:-2.2 340:0 341:0 342:0 343:1.221 344:0.03 345:0.485 346:0 347:0 348:0 349:0 \
    350:0 351:0 352:0.2 353:0.2 354:0.75 355:0.0035 356:0.003 357:0.1 358:0.0035 359:0 360:0.3 361:0.25 362:0.25 363:1.2 364:0.2 365:100 366:0.2 367:9000 368:1080 369:9000 370:1080 371:0 372:0 373:0.0001 \
    374:0.00015 375:0.2 376:10 377:0.9 378:0.45 379:1 380:1 381:2 382:0.05 383:10 384:30 385:1.5 386:3 387:2.5 388:1 389:7 390:3 391:1 392:2 393:1 394:0 395:0.6 396:0.2 397:0 398:0.4 399:-4 400:75 401:0.1 \
    402:0.1 403:0.052 404:1.5 405:-0.04 406:0.025 407:0.9 408:30 409:0.05 410:1 411:10 412:0.1 413:0.2 414:0.25 415:0.008 416:-0.001 417:0.02 418:0.3 419:0.125 420:0 421:0.6 422:0.2 423:0 424:0.4 425:4 \
    426:75 427:60 428:90 429:135 430:0 431:0.3 432:0.19 433:0 434:0 435:-10 436:70 437:1 438:0.05 439:0.052 440:1.2 441:0.05 442:0 443:0.8 444:10 445:0 446:0 447:0 448:0.001 449:0 450:0 451:0 452:0.8 \
    453:0.3 454:0 455:0 456:10 457:70 458:45 459:90 460:135 461:0.125 462:0.125 463:0 464:0 465:15 466:15 467:10 468:15 469:100000 470:15 471:0.6 472:0.6 473:2 474:0.2 475:0 476:0.5 477:0.25 478:0.05 479:2 \
    480:0.3 481:1.5 482:0.05 483:0.03 484:0.2 485:0.03 486:1.5 487:1.1 488:0.9 489:0.8 490:0.7 491:1 492:0 493:0 494:0 495:0 496:0 497:1 498:0 499:0 500:0.3 501:1 502:2 503:0.75 504:0.3 505:1 506:1.25 \
    507:0 508:2 509:0 510:0 511:0 512:0 513:2000 514:2 515:2 516:0.2 517:1 518:0 519:0 520:0.5 521:8 522:0.6 523:0.75 524:0.45 525:1 526:1 527:0 528:0 529:1 530:0.5 531:15 532:0 533:0.4 534:2 535:0 536:0.9 \
    537:0.8 538:0 539:0 540:100 541:160 542:0.2 543:80 544:85 545:0 546:0.9 547:-0.8 548:0 549:0 550:4.5 551:14 552:0 553:1 554:-5 555:0 556:0 557:0 558:0 559:0 560:-1 561:-1 562:-1 563:92.5 564:160 565:0 \
    566:5 567:2 568:1 569:1 570:4 571:0.1 572:0.05 573:0.2 574:0.15 575:0.05 576:-0.075 577:0.05 578:0.25 579:0.3 580:-0.15 581:0.05 582:-0.075 583:0 584:45 585:0 586:0.1 587:0.1 588:0 589:0 590:0 591:0 \
    592:0 593:0 594:1 595:0 596:0.5 597:1 598:0 599:0 600:1 601:1.5 602:0.6 603:0.6 604:0 605:255 606:0";

/// The paint each car begins with: the one on its card in the game's garage (`gui.sp`, named by `Picture1` of `vehiclestats.lua`). Cars that are not here begin with paint 0.
/// The game keeps no number for it, only the finished picture: every paint was drawn and compared with the card, then looked at (2026-12-28)
const FIRST: [(u32, u8); 114] = [
    (119, 1), (124, 2), (125, 2), (127, 5), (128, 1), (129, 1), (132, 3), (133, 2), (134, 5), (135, 1), (136, 3), (138, 8), (139, 4), (144, 6), (146, 4), (147, 2), (148, 6), (149, 6), (150, 4), (151, 3), (152, 2), (153, 7), (154, 1), (156, 1),
    (158, 4), (159, 5), (160, 4), (161, 4), (162, 5), (163, 1), (164, 2), (165, 1), (167, 2), (170, 2), (173, 3), (175, 1), (178, 4), (179, 1), (180, 3), (181, 3), (182, 2), (184, 1), (187, 8), (188, 1), (190, 8), (192, 2), (193, 4), (194, 2),
    (195, 3), (196, 4), (197, 3), (198, 4), (199, 5), (200, 6), (201, 2), (202, 4), (203, 4), (205, 3), (206, 5), (207, 2), (208, 1), (210, 3), (211, 5), (212, 5), (213, 2), (214, 4), (215, 5), (217, 5), (221, 7), (224, 6), (226, 2), (227, 3),
    (228, 2), (229, 2), (230, 9), (233, 2), (234, 1), (237, 9), (239, 6), (240, 2), (241, 7), (242, 5), (243, 1), (244, 8), (248, 3), (249, 1), (251, 8), (252, 9), (255, 4), (257, 5), (258, 4), (259, 2), (266, 2), (268, 2), (270, 2), (272, 2),
    (273, 5), (274, 6), (275, 5), (278, 4), (281, 1), (282, 2), (284, 3), (285, 2), (286, 5), (287, 6), (288, 5), (290, 4), (291, 2), (292, 9), (293, 5), (298, 3), (299, 4), (303, 1)];
/// Which of its paints a car begins with
pub fn first_paint(car: u32, paints: usize) -> usize { FIRST.iter().find(|f| f.0 == car).map_or(0, |f| f.1 as usize).min(paints.saturating_sub(1)) }

/// A colour from the palette: c2 facing the camera, c3 at the edges, then the clear coat
#[derive(Clone, Copy, Debug)]
pub struct Paint { pub c2: V3, pub c3: V3, pub power: f64, pub bias: f64, pub reflect: f64, pub reflect_power: f64, pub sheen: f64, pub sheen_power: f64 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Paint, Glass, Trim, Tyre, Chrome, Lights, Gloss, Chassis, Decal }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mask { None, Green, Alpha }
/// Vertices: position, normal, uv, sky light. groups: wheel (-1: body, always the first one), first vertex, count. bend: for the vertices of the body
pub struct Material { pub name: String, pub kind: Kind, pub tex: Option<usize>, pub packed: bool, pub inside: bool, pub spec: f64, pub spec_power: f64, pub mask: Mask, pub reflect: f64, pub f0: f64, pub fresnel: f64, /* the original look: reflection (amount, least, bias, power), highlight (strength, power, mask), how the picture is read (anisotropy, smaller versions blended, how many levels sharper) */ pub shine: [f64; 4], pub filter: (u32, bool, f32), pub sharp: (f64, f64, Mask), pub colour: V3, pub verts: Vec<f32>, pub groups: Vec<(i32, i32, i32)>, pub bend: Vec<Bend> }
/// What damage does to a point of the body: where it goes when fully crushed, the angles of its normal and how they change, its place on the sheet of scratches,
/// which panel's damage it takes and which loose panel it moves with (NONE: none)
/// lamp: what kind of lamp it is a part of (the game's number, 5 bits) and its colour (3 bits: red, two ambers, white, xenon), from 192 on a siren, see `lamp`; 0: none
#[derive(Clone, Copy)]
pub struct Bend { pub to: [f32; 3], pub turn: [f32; 4], pub scratch: [f32; 2], pub panel: u16, pub part: u16, pub lamp: u8, /* the panel whose damage breaks this lamp (NONE: none), and where across the car it is */ pub bulb: (u16, f32) }
/// A lamp: where, which way it looks, its colour (`TINTS`)
#[derive(Clone, Copy, Debug)] pub struct Bulb { pub at: V3, pub to: V3, pub tint: V3 }
/// LAMPS in surface.glsl: red, two ambers, white, xenon
pub const TINTS: [V3; 5] = [[0.588, 0., 0.], [1., 0.229, 0.001], [1., 0.361, 0.], [1., 0.958, 0.76], [0.876, 0.892, 1.]];
pub const NONE: u16 = u16::MAX;
/// The number of a lamp for the shader (`lamp` and `tint` in surface.glsl). kind, rhythm and colour as in the file. A siren: 192 + 4 * its rhythm (0x10 and 0x11 stand at 12 and 13) + blue, red, white, xenon.
/// The places of the rhythms 1 and 3, which no siren has, hold the ambers and the running lights that also flash. The headlights that flash (0x0B) are only sirens here, because in the city nothing else lights them (driversf-forza, research/lights-re.md)
fn lamp(kind: u8, rhythm: u8, colour: u8) -> u8 {
    let row = match rhythm { 0x10 => 12, 0x11 => 13, 12 | 13 | 1 | 3 => 0, r if r < 16 => r, _ => 0 };
    match kind & 31 {
        0x13 => 192 + 12 + (rhythm == 0x0B) as u8,
        0x09 | 0x0B | 0x0D..=0x0F => 192 + match colour { 4 | 5 => 4 + match rhythm { 6 => 1, 7 => 2, _ => 0 }, c => row * 4 + match c { 6 => 1, 8 => 2, 9 => 3, _ => 0 } },
        k => k | match colour { 6 => 0, 4 => 1, 5 => 2, 9 => 4, _ => 3 } << 5,
    }
}
/// Marks in the flags of a panel: which end of the car it belongs to
pub const FRONT: u32 = 1 << 22; pub const REAR: u32 = 1 << 23;
/// A panel with its own damage (UPVH, records with a body). role: 4 bonnet, 5 boot, 8 glass, 31-34 and 54-55 doors and wings, 35-36 bumpers, 38 the shell. over: the panel it hangs on. hinge: point, axis, limit. loose: it can come off
#[derive(Clone, Debug)]
pub struct Panel { pub role: u16, pub over: Option<usize>, pub flags: u32, pub hinge: Option<(V3, V3, f64)>, pub mid: V3, pub half: V3, /* its lamps */ pub bulbs: Vec<Bulb>, /* the marked place where its glass bursts, and which way */ pub glass: Option<(V3, V3)> }
impl Panel { pub fn loose(&self) -> bool { self.flags & 2 != 0 } pub fn swings(&self) -> bool { self.flags & 0x3F0000 != 0 && self.flags & 1 != 0 } }
/// bodies: how many versions of the body there are, like an open and a closed roof. scratches: the sheet of dents and scratches all cars share
/// shade: triangles (points only) of the simpler body that throws the shadow in the game
pub struct Car { pub shade: Vec<f32>, pub panels: Vec<Panel>, pub scratches: Option<(Uid, Dds)>, pub grime: Option<(Uid, Dds)>, pub materials: Vec<Material>, pub textures: Vec<(Uid, Dds)>, pub paints: Vec<Paint>, pub bodies: usize, pub drive: Drive, /* the needles of its instruments; a point of needle i moves with the part NEEDLE + i */ pub gauges: Vec<Gauge>, /* where the driver and the one beside him sit, the hub of the steering wheel, and the two seats behind (markers 10, 11, 47, 57, 58) */ pub seats: [Option<V3>; 5], /* worked out ahead for `Model::load`, and the steering wheel, looked for once */ pub ready: std::sync::Mutex<Option<crate::carmodel::Ready>>, pub wheel: std::sync::OnceLock<Option<Rim>> }

/// A needle of the dashboard, out of the game's table in UPVH (0x8902C0): the pin it turns on, the way the dial looks (into the dashboard), 1 revolutions or 2 speed, how many degrees for 5000 a minute or 80 mph
#[derive(Clone, Copy, Debug)] pub struct Gauge { pub at: V3, pub axis: V3, pub kind: u32, pub sweep: f64 }
pub const NEEDLE: u16 = 0xFF00;
/// A needle without an entry in that table (the Buggy, the digital dials of the MP4-12C): drawn with the body, it never moves
pub const STILL: u16 = NONE - 1;
/// Is a point that moves with this part on a needle
pub fn needle(part: u16) -> bool { part >= NEEDLE && part != NONE }
impl Gauge {
    /// How far it has turned, in radians (0x891670, 0x8A2610): at rest 0 a minute or 0 mph. idle, top: p40, p42; least, most: p606, p605. speed in m/s. The other needles of the game stand still
    pub fn angle(&self, rpm: f64, speed: f64, [idle, top, least, most]: [f64; 4]) -> f64 { self.sweep.to_radians() * match self.kind { 1 => rpm.min(top).max(idle) * 0.0002, crate::wipers::WIPER => crate::wipers::stroke(), 2 => (speed.abs() * 2.23704).min(most).max(least) * 0.0125, _ => 0. } }
    /// Where the needle is when it has turned by a, against the car
    pub fn turned(&self, a: f64) -> M4 { let (s, c) = a.sin_cos(); let x = self.axis; let t = |v: V3| add(add(mulk(v, c), cross(x, v), s), x, dot(x, v) * (1. - c)); matrix(t([1., 0., 0.]), t([0., 1., 0.]), t([0., 0., 1.]), sub(self.at, t(self.at))) }
}

/// The rim of a steering wheel in the car: its middle, the way it looks (to the driver), its radius and how thick it is (half)
#[derive(Clone, Copy, Debug)] pub struct Rim { pub mid: V3, pub axis: V3, pub r: f64, pub thick: f64 }
impl Rim { pub fn usual(hub: V3) -> Rim { let (s, c) = 24f64.to_radians().sin_cos(); Rim { mid: hub, axis: [0., s, -c], r: 0.176, thick: 0.014 } }
    /// Where the wheel is when it is turned by w, -1 to 1, against the car
    pub fn turned(&self, w: f64) -> M4 { let a = clamp(w, -1., 1.) * TURN; let axis = mulk(self.axis, -1.); let (s, c) = a.sin_cos(); let t = |v: V3| add(add(mulk(v, c), cross(axis, v), s), axis, dot(axis, v) * (1. - c)); matrix(t([1., 0., 0.]), t([0., 1., 0.]), t([0., 0., 1.]), sub(self.mid, t(self.mid))) }
    /// Which triangles are the wheel. verts: 9 numbers a point. What hangs together goes together: all of it must lie in the flat round space of the wheel
    pub fn own(&self, verts: &[f32]) -> Vec<bool> {
        let key = |v: &[f32]| [v[0], v[1], v[2]].map(|x| (x * 1e4).round() as i32); let mut at: crate::carmodel::Table<[i32; 3]> = Default::default(); let mut up: Vec<usize> = vec![]; let mut good: Vec<bool> = vec![]; fn top(up: &mut [usize], mut i: usize) -> usize { while up[i] != i { up[i] = up[up[i]]; i = up[i]; } i }
        let ids: Vec<usize> = verts.chunks_exact(9).map(|v| *at.entry(key(v)).or_insert_with(|| { let d = sub([v[0], v[1], v[2]].map(|x| x as f64), self.mid); let a = dot(d, self.axis); up.push(up.len()); let o = len(sub(d, mulk(self.axis, a))); good.push((-0.09..0.05).contains(&a) && o < self.r + self.thick + 0.012 || (-0.3..0.05).contains(&a) && o < 0.09); /* the column behind it hangs on it */ up.len() as u32 - 1 }) as usize).collect();
        for t in ids.chunks_exact(3) { for k in 1..3 { let (a, b) = (top(&mut up, t[0]), top(&mut up, t[k])); up[a] = b; } } for i in 0..up.len() { if !good[i] { let t = top(&mut up, i); good[t] = false; } } ids.chunks_exact(3).map(|t| good[top(&mut up, t[0])]).collect()
    } }
/// How far the wheel turns with the hands on it, in radians
pub const TURN: f64 = 0.6;
/// Where the driver sits. floor: the height the shoes stand on, front: how far ahead the room for the feet ends, roof: the lining over the head (none in an open car: infinite), side: how far from the middle of the car the door begins, all in the car
#[derive(Clone, Copy, Debug)] pub struct Seat { pub at: V3, pub rim: Rim, pub floor: f64, pub front: f64, pub roof: f64, pub side: f64, /* the marked places as the file has them: driver, beside him, behind */ pub chairs: [Option<V3>; 4] }
impl Car {
    /// The seat of the driver, with the room for the legs as it is in the mesh. The floor is the highest sheet that goes on level ahead of the cushion, under the steering wheel; where it ends or climbs is the wall behind the engine.
    /// In a few cars (126) the marker of the seat lies at the very bottom: then he sits a little higher
    pub fn seat(&self) -> Option<Seat> {
        let mut at = self.seats[0]?; let rim = self.rim().unwrap_or_else(|| Rim::usual(self.hub().unwrap_or(add(at, [0., 0.47, 0.43], 1.))));
        let rows = [0.5, 0.55, 0.6, 0.65, 0.7, 0.75].map(|z| self.layers(at[0], at[2] + z)); let has = |l: &[f64], y: f64| l.iter().any(|q| (q - y).abs() < 0.025);
        let floor = rows.iter().flatten().copied().filter(|y| *y < at[1] + 0.2 && rows.iter().filter(|l| has(l, *y)).count() >= 5).fold(f64::MIN, f64::max); let floor = if floor > f64::MIN { floor } else { at[1] - 0.15 };
        let mut front = 0.7; while front < 1. && [-0.15, 0., 0.15].into_iter().all(|x| has(&self.layers(at[0] + x, at[2] + front + 0.05), floor)) { front += 0.05; } // both feet need it: the wheel arch takes a part
        let front = at[2] + front;
        // a roof is there when it also covers the place between the seats. Of its sheets the lowest counts
        let top = |x: f64, z: f64| { let l = self.layers(x, at[2] + z); let t = *l.first()?; (t > at[1] + 0.5).then(|| (t, l.iter().copied().filter(|y| t - y < 0.08).fold(t, f64::min))) };
        let mid = [-0.3, 0.].map(|z| top(0., z)); let roof = if let [Some(a), Some(b)] = mid { let high = a.0.max(b.0) - 0.12; /* lower: a headrest under an open hatch */ [-0.4, -0.3, -0.2, -0.1, 0.].into_iter().flat_map(|z| [-0.08, 0.08].map(|x| top(at[0] + x, z))).flatten().filter(|t| t.0 > high).map(|t| t.1).fold(f64::INFINITY, f64::min) } else { f64::INFINITY };
        let far = at[0].abs(); let side = [0.2, 0.35, 0.5, 0.65].into_iter().flat_map(|z| [0.1, 0.2, 0.3].map(|y| self.across(floor + y, at[2] + z))).flatten().map(|x| x * if at[0] < 0. { -1. } else { 1. }).filter(|x| *x > far + 0.16).fold(f64::INFINITY, f64::min);
        let belly = [-0.1, 0., 0.1].into_iter().filter_map(|z| self.layers(at[0], at[2] + z).last().copied()).filter(|y| *y < at[1] + 0.2).fold(f64::MIN, f64::max); at[1] = at[1].max(belly + 0.06); let q = &self.seats; Some(Seat { at, rim, floor, front, roof, side, chairs: [q[0], q[1], q[3], q[4]] })
    }
    /// The heights of everything of the body that lies above or below one place of the car, from the top
    pub fn layers(&self, x: f64, z: f64) -> Vec<f64> { self.pierce(1, [x, 0., z]) }
    /// The same from side to side, at one height
    pub fn across(&self, y: f64, z: f64) -> Vec<f64> { self.pierce(0, [0., y, z]) }
    /// Where a line along the axis k through a point goes through the body, from the highest number. The needles of the instruments are no body: in the open Buggy a needle was taken for its side
    fn pierce(&self, k: usize, p: V3) -> Vec<f64> { let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        let mut all = vec![]; for m in &self.materials { let Some(g) = m.groups.first().filter(|g| g.0 < 0) else { continue }; for (i3, t) in m.verts[..g.2 as usize * 9].chunks_exact(27).enumerate() { if m.bend.get(i3 * 3).is_some_and(|b| needle(b.part)) { continue; }
            let [a, b, c] = [0, 9, 18].map(|k| [t[k] as f64, t[k + 1] as f64, t[k + 2] as f64]); let (e, f, d) = (sub(b, a), sub(c, a), sub(p, a)); let q = e[i] * f[j] - f[i] * e[j]; if q.abs() < 1e-9 { continue; }
            let (u, v) = ((d[i] * f[j] - f[i] * d[j]) / q, (e[i] * d[j] - d[i] * e[j]) / q); if u >= 0. && v >= 0. && u + v <= 1. { all.push(a[k] + u * e[k] + v * f[k]); }
        } } all.sort_by(|a, b| b.total_cmp(a)); all
    }
    /// The hub of the steering wheel. In car 243 the game's file has it 3 m over the roof: then the usual height over the seat
    fn hub(&self) -> Option<V3> { let h = self.seats[2]?; Some(match self.seats[0] { Some(s) if (h[1] - s[1]).abs() > 1. => [h[0], s[1] + 0.47, h[2]], _ => h }) }
    /// Looks for the ring of points around the hub: the tilt, place and radius with points all the way round
    pub fn rim(&self) -> Option<Rim> { *self.wheel.get_or_init(|| self.ring()) }
    fn ring(&self) -> Option<Rim> {
        let hub = self.hub()?; let mut p: Vec<V3> = vec![]; for m in &self.materials { for v in m.verts.chunks_exact(9) { let d = sub([v[0] as f64, v[1] as f64, v[2] as f64], hub); if len(d) < 0.27 { p.push(d); } } }
        let mut best = (0., Rim::usual(hub)); for tilt in 4..=20 { let (s, c) = (tilt as f64 * 3.).to_radians().sin_cos(); let (axis, up) = ([0., s, -c], [0., c, s]); let q: Vec<_> = p.iter().map(|d| (dot(*d, axis), d[0].hypot(dot(*d, up)), dot(*d, up).atan2(d[0]))).collect();
            for o in -8..=8 { let o = o as f64 * 0.01; let near: Vec<_> = q.iter().filter(|a| (a.0 - o).abs() < 0.016).collect(); for r in 0..=24 { let r = 0.14 + r as f64 * 0.004; let mut has = [0u32; 24]; for a in near.iter().filter(|a| (a.1 - r).abs() < 0.013) { has[((a.2 / std::f64::consts::TAU + 0.5) * 24.) as usize % 24] += 1; } let full = has.iter().filter(|n| **n > 0).count() as f64; let much = full + has.iter().map(|n| (*n).min(12)).sum::<u32>() as f64 * 0.01 - (tilt as f64 * 3. - 24.).abs() * 0.01; if much > best.0 { best = (much, Rim { mid: add(hub, axis, o), axis, r, thick: 0.014 }); } } } }
        if best.0 < 20. { return None; } let mut b = best.1; let mut ring = vec![];
        for _ in 0..12 { // then exactly: the tilt and the middle that leave no slope between the top and the bottom
            let up = norm(cross([1., 0., 0.], b.axis)); let up = if up[1] < 0. { mulk(up, -1.) } else { up }; ring = p.iter().map(|d| sub(add(*d, hub, 1.), b.mid)).map(|d| { let (x, y) = (d[0], dot(d, up)); (dot(d, b.axis), x.hypot(y), y) }).filter(|q| q.0.abs() < 0.024 && (q.1 - b.r).abs() < 0.024).collect::<Vec<(f64, f64, f64)>>(); if ring.len() < 12 { return None; }
            let n = ring.len() as f64; let mean = |f: &dyn Fn(&(f64, f64, f64)) -> f64| ring.iter().map(f).sum::<f64>() / n; let (a, r, y) = (mean(&|q| q.0), mean(&|q| q.1), mean(&|q| q.2)); let all = mean(&|q| (q.2 - y).powi(2)).max(1e-9); let (lean, off) = (mean(&|q| (q.0 - a) * (q.2 - y)) / all, mean(&|q| (q.1 - r) * (q.2 - y)) / all * r);
            b.axis = norm(add(b.axis, up, -lean * 0.8)); b.mid = add(add(b.mid, b.axis, (a - lean * y) * 0.8), up, off * 0.8); b.r += ((r - off * y / r) - b.r) * 0.8;
        }
        // how thick it is, and exactly where: only from the upper arc, where the hands are and no spokes
        let up = norm(cross([1., 0., 0.], b.axis)); let up = if up[1] < 0. { mulk(up, -1.) } else { up }; let arc: Vec<(f64, f64)> = p.iter().map(|d| sub(add(*d, hub, 1.), b.mid)).map(|d| (d, dot(d, up))).filter(|(d, y)| *y > 0.45 * d[0].hypot(*y)).map(|(d, y)| (dot(d, b.axis), d[0].hypot(y))).collect(); let (mut a, mut r) = ((-0.02, 0.02), (b.r - 0.02, b.r + 0.02));
        for _ in 0..6 { let (ca, cr) = ((a.0 + a.1) / 2., (r.0 + r.1) / 2.); let near: Vec<_> = arc.iter().filter(|q| (q.0 - ca).hypot(q.1 - cr) < 0.027).collect(); if near.len() < 12 { break; } let ends = |f: &dyn Fn(&(f64, f64)) -> f64| { let mut v: Vec<f64> = near.iter().map(|q| f(q)).collect(); v.sort_by(f64::total_cmp); (v[v.len() / 25], v[v.len() - 1 - v.len() / 25]) }; (a, r) = (ends(&|q| q.0), ends(&|q| q.1)); }
        Some(Rim { mid: add(b.mid, b.axis, (a.0 + a.1) / 2.), r: (r.0 + r.1) / 2., thick: clamp(((a.1 - a.0) + (r.1 - r.0)) / 4., 0.008, 0.02), ..b })
    }
}

/// One car of the list. class: the game's own label, like "Cop Car 04"
pub struct Info { pub id: u32, pub model: String, pub class: String, /* what it is in the game (0x88CF90): 1 a fire engine, 2 police, 3 an ambulance, 4 a tow truck (only lamps, no siren), 0 nothing special */ pub duty: u8 }

struct Params(HashMap<String, (u32, [u8; 16])>);
impl Params {
    fn add(&mut self, b: &[u8]) { let mut n = text(&b[..32]); if n.starts_with("ss_") { n += &format!(" {:08x}", u32_(b, 36)); } self.0.entry(n).or_insert((u32_(b, 48), b[32..48].try_into().unwrap())); }
    fn number(&self, n: &str) -> Option<f64> { self.0.get(n).filter(|p| p.0 == 1).map(|p| f32_(&p.1, 0) as f64) }
    fn colour(&self, n: &str) -> Option<V3> { self.0.get(n).filter(|p| p.0 == 3).map(|p| [0, 4, 8].map(|o| f32_(&p.1, o) as f64)) }
}
struct Look { path: String, tex: Option<Uid>, params: Params }
fn look(s: &impl Source, m: Entry) -> Res<(Uid, Look)> {
    let mut l = Look { path: text(&m.down(s, &["MATX"])?.read(s)?), tex: None, params: Params(HashMap::new()) };
    for c in m.kids(s)?.iter().filter(|c| c.is("MARC")) { for p in c.kids(s)?.iter().filter(|p| p.is("MARP")) { l.params.add(&p.read(s)?); } }
    l.tex = l.params.0.get("g_texDiffuseMap").filter(|p| p.0 == 9).map(|p| u64_(&p.1, 0)); Ok((u64_(&m.down(s, &["MAHE"])?.read(s)?, 0), l))
}
fn texture(s: &impl Source, t: Entry) -> Res<(Uid, Dds)> { Ok((u64_(&t.down(s, &["UIDC"])?.read(s)?, 0), Dds { bytes: t.down(s, &["DXTC"])?.read(s)?.into_owned() })) }

/// Vertex data: where each semantic starts and how many numbers of which type it has
struct Buffer { count: usize, stride: usize, parts: Vec<(u32, usize, u32, usize)>, data: Vec<u8> }
impl Buffer {
    fn has(&self, semantic: u32) -> Option<(usize, u32, usize)> { self.parts.iter().find(|p| p.0 == semantic).map(|p| (p.1, p.2, p.3)) }
    fn get(&self, (n, kind, at): (usize, u32, usize), i: usize) -> [f32; 4] {
        let mut out = [0.; 4]; let o = i * self.stride + at;
        for (k, x) in out.iter_mut().enumerate().take(n) { *x = match kind { 1 => u16_(&self.data, o + k * 2) as i16 as f32, 8 => from_half(u16_(&self.data, o + k * 2)), _ => self.data[o + k] as f32 }; } out
    }
}
struct Sub { material: Uid, vb: Uid, base: usize, ib: Uid, first: usize, count: usize }
/// Parts: their submodels at every level of detail
struct Shape { vbs: HashMap<Uid, Buffer>, ibs: HashMap<Uid, Vec<u16>>, subs: Vec<Sub>, parts: Vec<(Uid, Vec<usize>)>, shade: Vec<usize> }

fn shape(s: &impl Source, car: Entry) -> Res<Shape> {
    let mut m = Shape { vbs: HashMap::new(), ibs: HashMap::new(), subs: vec![], parts: vec![], shade: vec![] }; let mut names = HashMap::new();
    for e in car.down(s, &["MDXN", "DRSP"])?.kids(s)? {
        if e.is("VXCK") {
            let (h, d) = (e.down(s, &["VXHD"])?, e.down(s, &["VDCL"])?); let (h, d) = (h.read(s)?, d.read(s)?); let (mut parts, mut at) = (vec![], 0);
            for i in 0..u32_(&d, 0) as usize { let o = 4 + i * 16; let (n, kind) = (u32_(&d, o + 4) as usize, u32_(&d, o + 8)); parts.push((u32_(&d, o), n, kind, at)); at += n * if matches!(kind, 1 | 8) { 2 } else { 1 }; }
            let stride = u32_(&h, 12) as usize; if at != stride { return Err(format!("a vertex of {stride} bytes, {at} described")); }
            m.vbs.insert(u64_(&h, 0), Buffer { count: u32_(&h, 8) as usize, stride, parts, data: e.down(s, &["VXDT"])?.read(s)?.into_owned() });
        } else if e.is("IXCK") {
            let h = e.down(s, &["IXHD"])?; let h = h.read(s)?; if u32_(&h, 12) != 2 { return Err("indices of an unknown size".into()); }
            m.ibs.insert(u64_(&h, 0), e.down(s, &["IXDT"])?.read(s)?[..u32_(&h, 8) as usize * 2].chunks_exact(2).map(|b| u16_(b, 0)).collect());
        } else if e.is("SBMC") {
            let d = e.down(s, &["SBBH"])?; let d = d.read(s)?; names.insert(u64_(&d, 0), m.subs.len());
            m.subs.push(Sub { material: u64_(&d, 8), vb: u64_(&d, 16), base: u32_(&d, 0x20) as usize, ib: u64_(&d, 0x30), first: u32_(&d, 0x38) as usize, count: u32_(&d, 0x3C) as usize });
        }
    }
    let d = car.down(s, &["NONR", "MODL"])?; let d = d.read(s)?;
    for p in 0..u32_(&d, 0) as usize {
        let r = 0x10 + p * 0x60; let (lods, at) = (u32_(&d, r + 0x48) as usize, u32_(&d, r + 0x4C) as usize); let mut subs = vec![];
        for k in 0..lods { let o = at + k * 16; let from = subs.len(); let (n, list) = (u32_(&d, o + 4) as usize, u32_(&d, o + 8) as usize); for i in 0..n { subs.push(*names.get(&u64_(&d, list + i * 8)).ok_or("a part without its shape")?); } if p == 0 && (u32_(&d, o) == 8 || m.shade.is_empty()) { m.shade = subs[from..].to_vec(); } }
        m.parts.push((u64_(&d, r + 0x40), subs));
    }
    Ok(m)
}

/// Handling values: the car's own ones (VO3D) over the defaults
fn handling(b: &[u8]) -> Res<Vec<f64>> {
    if &b[4..8] != b"VO3D" { return Err("no handling data".into()); }
    let mut p = vec![0.; 700];
    for q in DEFAULTS.split(' ') { let (i, v) = q.split_once(':').unwrap(); let i: usize = i.parse().unwrap(); p[i] = if matches!(i, 239 | 594 | 604) { f32::from_bits(v.parse().unwrap()) as f64 } else { v.parse().unwrap() }; }
    for r in b[16..].chunks_exact(8).take(u32_(b, 12) as usize) { if let Some(q) = p.get_mut(u16_(r, 0) as usize) { *q = f32_(r, 4) as f64; } }
    Ok(p)
}
/// How far above the hub table the game draws the wheels of a standing car: front, rear
fn rest(p: &[f64], front: f64, rear: f64) -> [f64; 2] {
    const SAG: f64 = 17. / 100.; const RAMP: f64 = 0.1; let (mass, k, travel, dead) = (p[0], p[1], p[3], p[4]); let sag = dead.max(SAG * mass / k); let part = if front != rear { ((p[32] - rear) / (front - rear)).max(0.05).min(0.95) } else { 0.5 };
    let force = |c: f64, k: f64| { let e = if c > travel { (c - travel) * 5. + travel } else if c <= dead { 0. } else if c < dead + RAMP { (c - dead) / RAMP * (RAMP + dead) } else { c }; k * (1. + (c / travel).max(0.).min(1.) * p[507]) * e };
    [(part, 1.), (1. - part, p[505])].map(|(share, scale)| {
        let load = SAG * mass * 2. * share; let (mut lo, mut hi) = (0., 5.); for _ in 0..60 { let mid = (lo + hi) / 2.; if force(mid, k * scale) < load { lo = mid; } else { hi = mid; } }
        ((lo + hi) / 2. * (1. - k / p[469]) - sag - p[25]).max(p[292]).min(p[188])
    })
}
fn turned(q: [f64; 4]) -> [[f32; 3]; 3] {
    let n = q.iter().map(|x| x * x).sum::<f64>().sqrt(); let [x, y, z, w] = if n == 0. { q } else { q.map(|v| v / n) };
    [[1. - 2. * (y * y + z * z), 2. * (x * y - z * w), 2. * (x * z + y * w)], [2. * (x * y + z * w), 1. - 2. * (x * x + z * z), 2. * (y * z - x * w)], [2. * (x * z - y * w), 2. * (y * z + x * w), 1. - 2. * (x * x + y * y)]].map(|r| r.map(|x| x as f32))
}

pub const ALL: usize = usize::MAX;
pub struct Garage { pack: Pack, root: Vec<Entry>, slots: HashMap<u32, usize>, looks: HashMap<Uid, Look>, shared: HashMap<Uid, Entry>, fleet: std::sync::OnceLock<Vec<(u32, Vec<f64>)>>, /* the kind of each car (VSCT, byte 2), for trailer.rs */ kinds: HashMap<u32, u8>, pub list: Vec<Info> } // slots: car + 1000 * kind -> entry
impl Garage {
    pub fn open(path: &Path) -> Res<Garage> {
        let s = Pack::open(path)?; let root = root(&s)?; let common = *root.iter().find(|e| e.is("SSIC")).ok_or("no common car data")?; let nonr = common.down(&s, &["NONR"])?;
        let d = nonr.down(&s, &["SSLP"])?; let d = d.read(&s)?; let records: Vec<(u32, usize, u16)> = (0..u16_(&d, 2) as usize).map(|i| { let o = 0x1C + i * 6; (u16_(&d, o) as u32, u16_(&d, o + 2) as usize, u16_(&d, o + 4)) }).collect();
        let d = nonr.down(&s, &["VSCT"])?; let d = d.read(&s)?; let short: HashMap<u32, (String, u8)> = (0..u16_(&d, 6) as usize).map(|i| { let o = 8 + i * 28; (u16_(&d, o) as u32, (text(&d[o + 6..o + 22]), match d[o + 27] { k @ 0..=3 => k, 8 => 4, _ => 0 })) }).collect(); let kinds = (0..u16_(&d, 6) as usize).map(|i| 8 + i * 28).map(|o| (u16_(&d, o) as u32, d[o + 2])).collect();
        // names longer than 16 letters are cut there; the list of source files has them whole
        let full = match root.iter().find(|e| e.is("BINF")) { Some(e) => e.read(&s)?.iter().map(|&c| c as char).collect::<String>(), None => String::new() }; let full: Vec<&str> = full.split("\\Vehicles\\Vehicles\\").skip(1).filter_map(|p| p.split_once("\\Model\\")).map(|p| p.0).filter(|p| !p.contains('\\')).collect();
        let mut list = vec![];
        for &(id, slot, kind) in &records {
            if kind != 0 { continue; } let e = root.get(slot).ok_or("a car outside the archive")?; let name = short.get(&id).map_or("?", |s| s.0.as_str());
            let model = if full.contains(&name) { name } else { full.iter().find(|f| f.to_lowercase().starts_with(&name.to_lowercase())).copied().unwrap_or(name) }; list.push(Info { id, model: model.replace('_', " "), class: e.name(&s)?, duty: short.get(&id).map_or(0, |s| s.1) });
        }
        let (mut looks, mut shared) = (HashMap::new(), HashMap::new()); let c = s.part(&common)?;
        common.walk(&c, "MACO", &mut |m| { let (u, l) = look(&c, m)?; looks.insert(u, l); Ok(()) })?; common.walk(&c, "TEXC", &mut |t| { shared.insert(u64_(&t.down(&c, &["UIDC"])?.read(&c)?, 0), t); Ok(()) })?;
        for (id, f) in crate::mods::on().iter().flat_map(|m| &m.cars) { match crate::carfile::title(f) { Some(model) if !list.iter().any(|i| i.id == *id) => list.push(Info { id: *id, model, class: String::new(), duty: 0 }), _ => crate::log::note(&format!("not a car that can be read: {}", f.display())) } }
        Ok(Garage { pack: s, root, slots: records.iter().map(|r| (r.0, r.1)).collect(), looks, shared, fleet: Default::default(), kinds, list })
    }

    /// The sounds of a car: its table of events, its bank and, for 19 cars, the grains of the engine
    pub fn voice(&self, car: u32) -> Res<crate::sound::Voice> {
        let car = match crate::mods::car(car) { Some(f) => self.under(f, crate::carfile::open(f)?.like), None => car }; guarded(&format!("Sounds of car {car}"), || { let e = self.slots.get(&car).and_then(|&i| self.root.get(i)).ok_or("not in the game")?; let s = &self.pack; let v = e.down(s, &["NONR", "VSRT"])?; let g = match v.kid(s, "GRBK")? { Some(g) => Some(g.read(s)?), None => None }; crate::sound::Voice::read(&v.down(s, &["VSVH"])?.read(s)?, &v.down(s, &["SBAK"])?.read(s)?, g.as_deref()) })
    }
    /// The bank of tyres, wind and knocks that all cars share
    pub fn common_voice(path: &Path) -> Res<Vec<u8>> { let s = Pack::open(path)?; let e = *root(&s)?.iter().find(|e| e.is("SSIC")).ok_or("no common car data")?; Ok(e.down(&s, &["NONR", "VSRT", "SBAK"])?.read(&s)?.into_owned()) }
    /// The handling of every car of the game with four wheels: what a car from outside is measured against (handling.rs)
    pub fn fleet(&self) -> &[(u32, Vec<f64>)] {
        self.fleet.get_or_init(|| { let one = |id: u32| -> Res<Option<Vec<f64>>> { let e = self.slots.get(&id).and_then(|&i| self.root.get(i)).ok_or("not in the game")?; let part = |t| -> Res<Vec<u8>> { Ok(e.down(&self.pack, &["NONR", t])?.read(&self.pack)?.into_owned()) }; let h = part("UPVH")?; if h.len() < 0x54 || u16_(&h, 0x52) != 4 { return Ok(None); } Ok(Some(handling(&part("VO3D")?)?)) };
            self.list.iter().filter(|i| i.id < 1000).filter_map(|i| guarded(&format!("Handling of car {}", i.id), || one(i.id)).ok().flatten().map(|p| (i.id, p))).collect() })
    }
    /// Which car of the game a car from outside stands on: the one it names, or (0) the nearest to its real numbers
    fn under(&self, f: &Path, like: u32) -> u32 { if like != 0 { return like; } crate::handling::Specs::beside(f).and_then(|s| s.ok()).and_then(|s| crate::handling::nearest(&s, self.fleet())).unwrap_or(62) }
    /// A car from outside, with its real numbers turned into the game's when it brings some
    fn other(&self, f: &Path) -> Res<Car> {
        let p = crate::carfile::open(f)?; let mut c = p.on(self.read(self.under(f, p.like), 0)?)?;
        match crate::handling::Specs::beside(f) { Some(Ok(s)) => { let d = &mut c.drive; let z = |up: bool| d.wheels.iter().map(|w| w.0[2]).fold(0., |a: f64, b| if a == 0. || (b > a) == up { b } else { a }); let (a, b) = (z(false), z(true)); crate::handling::make(&s, &mut d.params, self.fleet(), b - a, (a + b) / 2., d.hub_y); } Some(Err(e)) => crate::log::note(&e), None => {} } Ok(c)
    }
    /// body: which version of the body; ALL: all of them at once, for the tests
    pub fn load(&self, car: u32, body: usize) -> Res<Car> { guarded(&format!("Car {car}"), || match crate::mods::car(car) { Some(f) => self.other(f), None => self.read(car, body) }.map(|mut c| { crate::mods::tune(car, &mut c.drive); c })) }
    fn read(&self, car: u32, body: usize) -> Res<Car> {
        let entry = |kind: u32| self.slots.get(&(car + kind * 1000)).and_then(|&i| self.root.get(i)).copied(); let main = entry(0).ok_or("not in the game")?; let clean = entry(2).ok_or("no exterior")?;
        let mut parts = vec![]; for e in [Some(main), entry(1), Some(clean)] { parts.push(match e { Some(e) => Some((e, self.pack.part(&e)?)), None => None }); }
        let (mut looks, mut textures) = (HashMap::new(), HashMap::new());
        for (e, s) in parts.iter().flatten() { for q in e.down(s, &["MDXN", "DRSP"])?.kids(s)? { if q.is("TEXC") { let (u, t) = texture(s, q)?; textures.insert(u, t); } else if q.is("MACO") { let (u, l) = look(s, q)?; looks.insert(u, l); } } }
        let (_, s) = parts[0].as_ref().unwrap(); let data = |tag| -> Res<Vec<u8>> { Ok(main.down(s, &["NONR", tag])?.read(s)?.into_owned()) };

        // paints: the first set that has the second tint colour
        let mut paints = vec![];
        if let Some(sets) = main.down(s, &["NONR"])?.kid(s, "SPSR")? { for set in sets.kids(s)?.iter().filter(|e| e.is("SPSS")) {
            for p in set.kids(s)? {
                let mut q = Params(HashMap::new()); for m in p.kids(s)?.iter().filter(|m| m.is("MARP")) { q.add(&m.read(s)?); } let or = |n: &str, d| q.number(n).unwrap_or(d);
                let (Some(c2), Some(c3)) = (q.colour("g_vec3TintColour2"), q.colour("g_vec3TintColour3")) else { break };
                paints.push(Paint { c2, c3, power: or("g_fresnelpower", 1.), bias: or("g_fresnelbias", 0.), reflect: or("g_hCustomReflectionAmount", 0.5), reflect_power: or("g_hCustomFresnelPower", 1.), sheen: or("g_hSecondSpecularIntensity", 0.1), sheen_power: or("g_hSecondSpecularPower", 5.) });
            }
            if !paints.is_empty() { break; }
        } }

        // wheels (UPVH): place and turn of every hub, and which wheel shape goes on which hub
        let h = data("UPVH")?; if &h[..4] != b"AWHF" { return Err("no wheel table".into()); }
        let (records, wheels) = (u32_(&h, 16) as usize, u16_(&h, 0x52) as usize); let mut at = 0x60 + records * 0x50;
        let mut table = |n: usize, size: usize| { let o = at; at += n * size; o }; let byte = |o: usize| h[o] as usize; let word = |o: usize| u16_(&h, o) as usize;
        let (hinges, shapes) = (table(byte(0x2A), 0x30), table(byte(0x2B), 0xB0));
        let marks = table(word(0x28), 0x20); let seats = [10u16, 11, 47, 57, 58].map(|role| (0..records).map(|i| 0x60 + i * 0x50).find(|r| u16_(&h, r + 8) == 3 && u16_(&h, r + 0x0A) == role).map(|r| marks + u16_(&h, r + 0x1A) as usize * 0x20).filter(|o| o + 12 <= h.len()).map(|o| [0, 4, 8].map(|k| f32_(&h, o + k) as f64)));
        // where the glass of a panel bursts: a marker chosen by the panel's role, for all others role 0, which few cars have; the marker's own z looks into the car (0x885050, 0x882DF0)
        let burst = |role: u16| { let want = match role { 8 => 63, 38 => 64, 31 => 65, 54 => 66, 32 => 67, 55 => 68, _ => 0 }; (0..records).map(|i| 0x60 + i * 0x50).find(|r| u16_(&h, r + 8) == 3 && u16_(&h, r + 0x0A) == want).map(|r| marks + u16_(&h, r + 0x1A) as usize * 0x20).filter(|o| o + 32 <= h.len()).map(|o| { let f = |k: usize| f32_(&h, o + k * 4) as f64; let (x, y, z, w) = (f(4), f(5), f(6), f(7)); ([f(0), f(1), f(2)], [2. * (x * z + w * y), 2. * (y * z - w * x), 1. - 2. * (x * x + y * y)]) }) };
        // the ends of the exhaust: role 77, it blows along the marker's own -z (0x88E310, 0x881DD0); there is room for four
        let pipes: Vec<(V3, V3)> = (0..records).map(|i| 0x60 + i * 0x50).filter(|r| u16_(&h, r + 8) == 3 && u16_(&h, r + 0x0A) == 77).map(|r| marks + u16_(&h, r + 0x1A) as usize * 0x20).filter(|o| o + 32 <= h.len()).take(4).map(|o| { let f = |k: usize| f32_(&h, o + k * 4) as f64; let (x, y, z, w) = (f(4), f(5), f(6), f(7)); ([f(0), f(1), f(2)], [-2. * (x * z + w * y), -2. * (y * z - w * x), 2. * (x * x + y * y) - 1.]) }).collect();
        // where a trail of light begins (GameVehicleResource.setTrail): role 85
        let tails: Vec<V3> = (0..records).map(|i| 0x60 + i * 0x50).filter(|r| u16_(&h, r + 8) == 3 && u16_(&h, r + 0x0A) == 85).map(|r| marks + u16_(&h, r + 0x1A) as usize * 0x20).filter(|o| o + 12 <= h.len()).take(2).map(|o| [0, 4, 8].map(|k| f32_(&h, o + k) as f64)).collect();
        let dials = table(byte(0x2C), 0x30); let gauges: Vec<Gauge> = (0..byte(0x2C)).map(|i| dials + i * 0x30).filter(|o| o + 0x30 <= h.len()).map(|o| { let f = |k: usize| f32_(&h, o + k * 4) as f64; let (x, y, z, w) = (f(4), f(5), f(6), f(7)); Gauge { at: [f(0), f(1), f(2)], axis: norm([2. * (x * z + w * y), 2. * (y * z - w * x), 1. - 2. * (x * x + y * y)]), kind: u32_(&h, o + 32), sweep: u32_(&h, o + 36) as f64 } }).collect();
        for (n, size) in [(byte(0x2D), 0x10), (word(0x26), 0x14)] { table(n, size); }
        // lamps (driversf-forza, research/lights.md): number, colour, kind. The points of a lamp carry its number + 1
        let first = table(word(0x32), 0x40); let lights = first; let mut wired: HashMap<u8, (u16, f32)> = HashMap::new(); let lamps: HashMap<u8, u8> = (0..word(0x32)).map(|i| first + i * 0x40).filter(|o| o + 0x40 <= h.len()).map(|o| (h[o + 0x28] + 1, lamp(h[o + 0x2F], h[o + 0x2C], h[o + 0x2E]))).collect();
        let (n_links, links) = (word(0x36), table(word(0x36), 0x10)); table(word(0x50), 0x20); let first = table(wheels, 0x20);
        let mut hubs: Vec<([f32; 3], [[f32; 3]; 3])> = (0..wheels).map(|i| { let o = first + i * 0x20; ([0, 4, 8].map(|k| f32_(&h, o + k)), turned([16, 20, 24, 28].map(|k| f32_(&h, o + k) as f64))) }).collect(); if hubs.is_empty() { return Err("no wheels".into()); }
        let params = handling(&data("VO3D")?)?; let hub_y = hubs.iter().map(|h| h.0[1] as f64).sum::<f64>() / wheels as f64;
        if wheels > 1 { // from the table to a car standing on its springs
            let zs: Vec<f64> = hubs.iter().map(|h| h.0[2] as f64).collect(); let mid = zs.iter().sum::<f64>() / wheels as f64; let mean = |front: bool| { let q: Vec<f64> = zs.iter().copied().filter(|z| (*z > mid) == front).collect(); if q.is_empty() { zs[0] } else { q.iter().sum::<f64>() / q.len() as f64 } };
            let up = rest(&params, mean(true), mean(false)); for h in &mut hubs { h.0[1] += up[(h.0[2] as f64 <= mid) as usize] as f32; }
        }
        let mut on: HashMap<Uid, Vec<usize>> = HashMap::new(); let mut bodies: Vec<[Uid; 2]> = vec![]; // versions of the body: parts of the interior and the exterior
        for r in (0..records).map(|i| 0x60 + i * 0x50) {
            let (link, wheel) = (u16_(&h, r + 0x3E) as i16, u16_(&h, r + 0x42) as i16);
            if u16_(&h, r + 8) == 5 && link >= 0 && (link as usize) < n_links { bodies.push([0, 8].map(|o| u64_(&h, links + link as usize * 0x10 + o).rotate_left(32))); } if u16_(&h, r + 8) != 2 || link < 0 || link as usize >= n_links || wheel < 0 || wheel as usize >= wheels { continue; }
            let part = u64_(&h, links + link as usize * 0x10 + 8); if part != u64::MAX { let v = on.entry(part.rotate_left(32)).or_default(); if !v.contains(&(wheel as usize)) { v.push(wheel as usize); v.sort(); } }
        }

        // panels: records lie depth first, each with the number of records under it
        let (mut panels, mut of_model, mut of_slot): (Vec<Panel>, HashMap<u8, u16>, HashMap<u8, u16>) = (vec![], HashMap::new(), HashMap::new()); let mut above: Vec<(usize, Option<usize>, Option<usize>)> = vec![]; let boxes = h.len() - u32_(&h, 0x18) as usize + 0x10;
        // what the game collides with: record 0 has the box around the whole car (the first one), then the body, the cabin and the slopes of the bonnet and the boot
        let hull = { let c = u32_(&h, 0x60 + 0x20) as i32; let q = boxes + c.max(0) as usize; let n = if c >= 0 && q + 0x70 <= h.len() { h[q + 12] as usize } else { 0 }; let mut all: Vec<V3> = vec![];
            for i in (if n > 1 { 1 } else { 0 })..n { let b = q + 0x10 + i * 0x60; if b + 0x60 > h.len() || u32_(&h, b + 0x40) != 0x60 { break; } if h[b + 0x44] != 0 || u16_(&h, b + 0x46) & 3 != 0 { continue; } let v = |o: usize| [0, 4, 8].map(|k| f32_(&h, b + o + k) as f64); let (x, y, z, mid, half) = (v(0), v(0x10), v(0x20), v(0x30), v(0x50));
                let mut put = |s: V3| all.push([0, 1, 2].map(|k| mid[k] + x[k] * half[0] * s[0] + y[k] * half[1] * s[1] + z[k] * half[2] * s[2])); for a in [-1., 1.] { for b in [-1., 1.] { for c in [-1., 1.] { put([a, b, c]); } } if i < 2 { for c in [-0.5, 0., 0.5] { put([a, -1., c]); } } } }
            all };
        let shell = { let c = u32_(&h, 0x60 + 0x20) as i32; let q = boxes + c.max(0) as usize; if c >= 0 && q + 0x70 <= h.len() && u32_(&h, q + 12) > 0 { let v = |o: usize| [0, 4, 8].map(|k| f32_(&h, q + 0x10 + o + k) as f64); let (mid, half) = (v(0x30), v(0x50)); Some(([0, 1, 2].map(|k| mid[k] - half[k]), [0, 1, 2].map(|k| mid[k] + half[k]))) } else { None } };
        // all shapes of record 0 and the two places of a tow hitch (trailer.rs)
        let tow = { let c = u32_(&h, 0x60 + 0x20) as i32; let q = boxes + c.max(0) as usize; let n = if c >= 0 && q + 0x70 <= h.len() { h[q + 12] as usize } else { 0 }; let mut at = q + 0x10; let mut blocks = vec![];
            for _ in 0..n { if at + 0x60 > h.len() { break; } let v = |o: usize| [0, 4, 8].map(|k| f32_(&h, at + o + k) as f64); if h[at + 0x44] == 0 { blocks.push(crate::trailer::Block { axes: [v(0), v(0x10), v(0x20)], mid: v(0x30), half: v(0x50), bits: u16_(&h, at + 0x46) }); } at += u32_(&h, at + 0x40).max(0x60) as usize; }
            let [hook, nose] = [45u16, 46].map(|role| (0..records).map(|i| 0x60 + i * 0x50).find(|r| u16_(&h, r + 8) == 3 && u16_(&h, r + 0x0A) == role).map(|r| marks + u16_(&h, r + 0x1A) as usize * 0x20).filter(|o| o + 12 <= h.len()).map(|o| [0, 4, 8].map(|k| f32_(&h, o + k) as f64))); crate::trailer::Tow { kind: self.kinds.get(&car).copied().unwrap_or(0), hook, nose, blocks } };
        // the front structure (role 37) and all that hangs under it belong to the front, a list of roles to the rear: the program marks them while it reads a car, the files do not (0x88E310, 0x88C770)
        let mut front = 0;
        for i in 0..records {
            let r = 0x60 + i * 0x50; let role = u16_(&h, r + 0x0A); if role == 37 { front = i + u16_(&h, r + 0x14) as usize; } let end = if i < front { FRONT } else if u16_(&h, r + 8) == 1 && matches!(role, 5 | 10 | 11 | 15 | 36 | 38 | 39 | 46..=49 | 72 | 73 | 80 | 81 | 115 | 124) { REAR } else { 0 }; while above.last().is_some_and(|a| a.0 <= i) { above.pop(); } let (mut own, mut part) = above.last().map_or((None, None), |a| (a.1, a.2)); let int = |o: usize| u16_(&h, r + o) as i16; let (body, hinge) = (int(0x1E), int(0x1C));
            if u16_(&h, r + 8) == 1 {
                let v = |o: usize| [0, 4, 8].map(|k| f32_(&h, o + k) as f64);
                if body >= 0 && (body as usize) < byte(0x2B) {
                    let b = shapes + body as usize * 0xB0; let p = v(b + 0x30); let mid = [0, 1, 2].map(|k| -dot(v(b + k * 16), p)); let c = u32_(&h, r + 0x20) as i32; let half = if c >= 0 && boxes + c as usize + 0x70 <= h.len() { v(boxes + c as usize + 0x60) } else { [0.; 3] };
                    let hinge = if hinge >= 0 && (hinge as usize) < byte(0x2A) { let o = hinges + hinge as usize * 0x30; Some((v(o), v(o + 16), f32_(&h, o + 32) as f64)) } else { None };
                    panels.push(Panel { role: u16_(&h, r + 0x0A), over: part, flags: u32_(&h, r + 0x10) & !(FRONT | REAR) | end, hinge, mid, half, bulbs: vec![], glass: burst(u16_(&h, r + 0x0A)) }); own = Some(panels.len() - 1); if panels[panels.len() - 1].loose() && int(0x34) >= 0 { part = own; }
                }
                if let Some(o) = own { of_model.entry(int(0x2A) as u8).or_insert(o as u16); } if let (Some(p), true) = (part, int(0x34) > 0) { of_slot.entry(int(0x34) as u8).or_insert(p as u16); }
            }
            // a lamp hangs on the nearest panel above it (0x8E84A0): its number in the table of lamps
            let n = int(0x30); if let (0..0x20, Some(p)) = (n, own) { let o = lights + n as usize * 0x40; if (n as usize) < word(0x32) && o + 0x40 <= h.len() && !wired.contains_key(&(h[o + 0x28] + 1)) {
                let f = |k: usize| f32_(&h, o + k * 4) as f64; let at = [f(0), f(1), f(2)]; wired.insert(h[o + 0x28] + 1, (p as u16, at[0] as f32));
                panels[p].bulbs.push(Bulb { at, /* a direction, not a turn: the same numbers as in the game's events 23 (fx_wall.calls, fx_blow.calls) */ to: [f(4), f(5), f(6)], tint: TINTS[match h[o + 0x2E] { 6 => 0, 4 => 1, 5 => 2, 9 => 4, _ => 3 }] }); } }
            above.push((i + u16_(&h, r + 0x14).max(1) as usize, own, part));
        }

        // triangles by material and by the wheel they turn with
        struct Pile { m: Material, tex: Option<Uid>, by: BTreeMap<i32, Vec<f32>>, bend: Vec<Bend> }
        let mut piles: Vec<Pile> = vec![]; let mut known: HashMap<(Uid, u8), usize> = HashMap::new(); let first_paint = paints.first().map_or([0.3, 0.02, 0.02], |p| p.c2);
        let mut pile = |piles: &mut Vec<Pile>, uid: Uid, inside: bool, wheel: bool| -> usize {
            let l = looks.get(&uid).or_else(|| self.looks.get(&uid)); let path = l.map_or("", |l| l.path.as_str()); let name = path.rsplit(['\\', '/']).next().unwrap_or("").to_string(); let low = name.to_lowercase();
            let class = if PAINT.contains(&uid) { 0 } else if GLASS.contains(&uid) { 1 } else if TRIM.contains(&uid) { 2 } else if TYRE.contains(&uid) { 3 } else if CHROME.contains(&uid) { 4 } else if inside { 5 } else if low.contains("_lights") { 6 } else if wheel { 7 } else { 8 };
            *known.entry((uid, class + inside as u8 * 16)).or_insert_with(|| { // the cabin has its own panels of the body, in the same places as the outer ones: apart, so that they lie deeper
                let own = looks.contains_key(&uid); let number = |n: &str, d: f64| if own { l.and_then(|l| l.params.number(n)).unwrap_or(d) } else { d };
                let kind = match class { 0 => Kind::Paint, 1 => Kind::Glass, 2 => Kind::Trim, 3 => Kind::Tyre, 4 => Kind::Chrome,
                    _ if low.contains("_lights") || l.is_some_and(|l| l.params.0.contains_key("g_texDecalNormalMap")) => if number("g_hSpecularIntensity", 1.) >= 0.5 { Kind::Lights } else { Kind::Gloss }, _ => Kind::Chassis };
                // how the game's programs light each kind (driversf-forza, research/forza-materials.md, "Gloss")
                let (spec, spec_power, mask, reflect, f0, fresnel) = match kind {
                    Kind::Paint => (1., 1500., Mask::Green, 0., 0., 1.), Kind::Glass => (0., 1., Mask::None, 0., 0., 1.), Kind::Trim => (0.01, 7.5, Mask::Green, 0., 0., 5.), Kind::Chrome => (1., 150., Mask::Green, 1., 1., 5.), Kind::Tyre => (1., 30., Mask::Green, 0.5, 0.2, 1.),
                    Kind::Lights | Kind::Gloss => (number("g_hSpecularIntensity", 1.).max(0.), number("g_hSpecularPower", 150.).max(1.), Mask::None, number("g_hReflectionAmount", 1.).max(0.), number("g_hReflectionFresnelBias", 0.).max(0.).min(1.), number("g_hFresnelPower", 1.).max(0.5)),
                    Kind::Chassis | Kind::Decal => (0.03, 24., Mask::Alpha, 0., 0., 5.),
                };
                let rim = class == 7 && !own && kind == Kind::Chassis; let sharp = if rim { (1., 30., Mask::Green) } else { (spec, spec_power, mask) };
                let shine = match kind { Kind::Chrome => [1., 1., 0., 1.], Kind::Tyre => [0.5, 0.2, 0., 1.], Kind::Glass => [0.25, 0.2, -0.1, 1.], Kind::Lights | Kind::Gloss => [number("g_hReflectionAmount", 1.), number("g_fCubemapFresnelMin", 0.2), number("g_hReflectionFresnelBias", -0.5), number("g_hFresnelPower", 1.)], _ if rim => [1., 0.2, 0., 1.], _ => [0.; 4] };
                let (kind, reflect) = if low.contains("global_props") { (Kind::Decal, 0.) } else { (kind, reflect) }; // a colour sheet of decals with rs_alphablendenable (confirmed in the files)
                let tex = l.and_then(|l| l.tex).filter(|t| textures.contains_key(t) || self.shared.contains_key(t)); let packed = kind != Kind::Decal && tex.is_some_and(|t| !textures.contains_key(&t));
                let colour = match kind { Kind::Paint => first_paint, Kind::Trim => [0.02, 0.02, 0.022], Kind::Tyre => [0.018; 3], Kind::Chrome => [0.85, 0.86, 0.88], _ => [0.3; 3] };
                let set = |n: &str| l.and_then(|l| l.params.0.get(&format!("{n} fdb50002"))).map(|p| u32_(&p.1, 8)); let filter = (set("ss_maxanisotropy").unwrap_or(0), set("ss_mipfilter") != Some(0), set("ss_mipmaplodbias").unwrap_or(0) as i32 as f32 / 65536.);
                piles.push(Pile { m: Material { filter, name, kind, tex: None, packed, inside: true, spec, spec_power, mask, reflect, f0, fresnel, shine, sharp, colour, verts: vec![], groups: vec![], bend: vec![] }, tex, by: BTreeMap::new(), bend: vec![] }); piles.len() - 1
            })
        };
        let mut radius = vec![0f32; wheels];
        for (kind, at) in [(2, 2), (1, 1)] {
            let Some((e, s)) = &parts[at] else { continue }; let m = shape(s, *e)?; let mut seen = HashSet::new();
            let shown = |uid: &Uid| body == ALL || bodies.get(body.min(bodies.len().max(1) - 1)).is_none_or(|b| b[kind as usize - 1] == *uid) || bodies.iter().all(|b| b[kind as usize - 1] != *uid);
            for (uid, subs) in m.parts.iter().filter(|p| shown(&p.0)) {
                // the game's table says which parts are wheels. driversf-forza takes every part with a tyre: in 8 cars that is the whole body, with the spare wheel in it
                let places = if kind == 2 { on.get(uid) } else { None }; let (wheel, places) = (places.is_some(), places.map_or(&[][..], |p| p));
                for q in subs.iter().map(|&i| &m.subs[i]) {
                    if !seen.insert((q.vb, q.ib, q.first, q.count, q.base)) { continue; } // parts that list the same shape
                    let (vb, ib) = (m.vbs.get(&q.vb).ok_or("a shape without vertices")?, m.ibs.get(&q.ib).ok_or("a shape without indices")?); let ib = &ib[q.first..q.first + q.count];
                    if kind == 1 && GLASS.contains(&q.material) { continue; } let needles = kind == 1 && vb.stride == 20; // the outer glass covers the cabin; needles have no normals, the third number of their uv says which gauge
                    if wheel { if let Some(p) = vb.has(9).filter(|p| p.0 > 3) { let mut any = false; if ib.iter().map(|&i| i as usize + q.base).filter(|&i| i < vb.count).all(|i| { any = true; vb.get(p, i)[3] == 2. }) && any { continue; } } } // blurred spokes, seen only at speed
                    let (pos, nrm, uv) = (vb.has(0).ok_or("a shape without positions")?, vb.has(5), vb.has(8)); let n = pile(&mut piles, q.material, kind == 1, wheel); piles[n].m.inside &= kind == 1; let still = [None]; let places: Vec<Option<usize>> = places.iter().map(|&i| Some(i)).collect();
                    for place in if wheel { &places[..] } else { &still[..] } {
                        let (crush, whose, pile) = (vb.has(12).filter(|p| p.0 > 2), vb.has(9).filter(|p| p.0 > 1), &mut piles[n]); let (out, bend) = (pile.by.entry(place.map_or(-1, |i| i as i32)).or_default(), &mut pile.bend);
                        for t in ib.chunks_exact(3) {
                            let t = [0, 1, 2].map(|k| t[k] as usize + q.base); if t.iter().any(|&i| i >= vb.count) { continue; }
                            let turn = |v: [f32; 3]| place.map_or(v, |i| hubs[i].1.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2]));
                            let points = t.map(|i| { let p = vb.get(pos, i); let v = turn([p[0] / 4096., p[1] / 4096., p[2] / 4096.]); (place.map_or(v, |i| std::array::from_fn(|k| v[k] + hubs[i].0[k])), if pos.0 > 3 { p[3] / 4096. } else { 0.5 }) });
                            let flat = || { let d = |a: usize| -> [f32; 3] { std::array::from_fn(|k| points[a].0[k] - points[0].0[k]) }; let (a, b) = (d(1), d(2)); let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]; let l = n.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-12); n.map(|x| x / l) };
                            for (k, &i) in t.iter().enumerate() {
                                let (p, ao) = points[k]; let n = match nrm { Some(e) => { const PI: f32 = std::f32::consts::PI; let q = vb.get(e, i); let (a, b) = (q[0] / 127.5 * PI - PI, q[1] / 127.5 * PI - PI); turn([a.sin() * b.sin(), a.cos(), a.sin() * b.cos()]) } None => flat() };
                                let u = uv.map_or([0.; 4], |e| vb.get(e, i)); out.extend([p[0], p[1], p[2], n[0], n[1], n[2], u[0], u[1], ao]);
                                if place.is_none() {
                                    let to = crush.map_or(p, |c| { let v = vb.get(c, i); [v[0], v[1], v[2]] }); let w = whose.map_or([0.; 4], |w| vb.get(w, i)); let part = if needles { gauges.iter().position(|g| g.kind == u[2] as u32).map_or(STILL, |i| NEEDLE + i as u16) } else { of_slot.get(&(w[0] as u8)).copied().unwrap_or(NONE) }; let u = if needles { [u[0], u[1], 0., 0.] } else { u };
                                    let turn = nrm.map_or([0.; 4], |e| { const PI: f32 = std::f32::consts::PI; let q = vb.get(e, i); let d = |x: f32| if (x - 127.5).abs() < 1. { 0. } else { (x - 127.5) / 127.5 * PI }; [q[0] / 127.5 * PI - PI, q[1] / 127.5 * PI - PI, if e.0 > 3 { d(q[2]) } else { 0. }, if e.0 > 3 { d(q[3]) } else { 0. }] });
                                    bend.push(Bend { to, turn, scratch: [u[2], u[3]], panel: of_model.get(&(w[1] as u8)).copied().unwrap_or(NONE), part, lamp: lamps.get(&(w[2] as u8)).copied().unwrap_or(0), bulb: wired.get(&(w[2] as u8)).copied().unwrap_or((NONE, 0.)) });
                                }
                                if let Some(i) = place { radius[*i] = radius[*i].max((p[1] - hubs[*i].0[1]).hypot(p[2] - hubs[*i].0[2])); }
                            }
                        }
                    }
                }
            }
        }
        let (mut out, mut used): (Vec<Material>, Vec<Uid>) = (vec![], vec![]); let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for mut p in piles {
            for (wheel, v) in p.by { if v.is_empty() { continue; } p.m.groups.push((wheel, p.m.verts.len() as i32 / 9, v.len() as i32 / 9)); p.m.verts.extend(v); } p.m.bend = p.bend; if p.m.verts.is_empty() { continue; }
            for v in p.m.verts.chunks_exact(9) { for k in 0..3 { lo[k] = lo[k].min(v[k]); hi[k] = hi[k].max(v[k]); } }
            p.m.tex = p.tex.map(|t| used.iter().position(|u| *u == t).unwrap_or_else(|| { used.push(t); used.len() - 1 })); out.push(p.m);
        }
        let mut sheets = vec![]; for u in used { sheets.push(match textures.remove(&u) { Some(t) => (u, t), None => texture(&self.pack, self.shared[&u])? }); }
        let most = radius.iter().copied().fold(0f32, f32::max); if most <= 0. { return Err("wheels without a shape".into()); } let wide = |v: [f32; 3]| v.map(|x| x as f64);
        let drive = Drive { params, wheels: hubs.iter().zip(&radius).map(|(h, &r)| (wide(h.0), if r > 0. { r } else { most } as f64)).collect(), hub_y, min: wide(lo), max: wide(hi), shell, hull, pipes, tails, tow };
        let scratches = match self.shared.get(&SCRATCHES) { Some(&t) => Some(texture(&self.pack, t)?), None => None };
        let grime = match self.shared.get(&GRIME) { Some(&t) => Some(texture(&self.pack, t)?), None => None };
        let mut shade = vec![]; if let Some((e, s)) = &parts[0] { let m = shape(s, *e)?; for q in m.shade.iter().map(|&i| &m.subs[i]) { // set 8 of the first part, no wheels: of all the shapes in the file only this one gives the game's shadow (measured on car 62, 0.04 % of the points differ)
            let (vb, ib) = (m.vbs.get(&q.vb).ok_or("a shadow without vertices")?, m.ibs.get(&q.ib).ok_or("a shadow without indices")?); let pos = vb.has(0).ok_or("a shadow without positions")?;
            for t in ib[q.first..q.first + q.count].chunks_exact(3) { let t = [0, 1, 2].map(|k| t[k] as usize + q.base); if t.iter().all(|&i| i < vb.count) { for i in t { shade.extend(vb.get(pos, i)[..3].iter().map(|x| x / 4096.)); } } }
        } }
        let mut gauges = gauges; crate::wipers::find(&mut out, &mut gauges, if seats[0].is_some_and(|s: V3| s[0] > 0.) { 1. } else { -1. }); Ok(Car { ready: Default::default(), wheel: Default::default(), gauges, seats, shade, panels, scratches, grime, materials: out, textures: sheets, paints, bodies: bodies.len().max(1), drive })
    }
}
#[cfg(test)] mod duty {
    /// Which cars have a siren: the table of the game names them. Needs the game
    /// A siren and an ordinary lamp never share a number, and every rhythm keeps its own
    #[test] fn lamps_of_sirens() {
        use super::lamp; for k in 0..32 { for v in 0..0x12 { for c in 0..10 { let siren = matches!(k, 0x09 | 0x0B | 0x0D..=0x0F | 0x13); assert_eq!(lamp(k, v, c) >= 192, siren, "{k:x} {v:x} {c}"); } } }
        assert_eq!([(9, 0x10, 0), (9, 0x11, 6), (0xF, 0xA, 6), (0xD, 0xF, 0), (0x13, 0xB, 8), (9, 6, 4)].map(|(k, v, c)| lamp(k, v, c)), [192 + 48, 192 + 53, 192 + 41, 192 + 60, 192 + 13, 192 + 5]);
    }
    #[test] fn who_has_a_siren() {
        let Some(game) = crate::data::find_game() else { println!("no game here"); return }; let g = crate::data::garage(&game).unwrap(); let mut n = [0; 5];
        for i in &g.list { n[i.duty as usize] += 1; if i.duty > 0 { println!("{} {} {}: {}", i.id, i.model, i.class, i.duty); } } println!("{n:?}");
        let of = |id: u32| g.list.iter().find(|i| i.id == id).unwrap().duty; assert_eq!(crate::traffic::COPS.map(of), [2; 3]); assert_eq!(of(62), 0); assert!(n[1] > 0 && n[3] > 0 && n[4] > 0 && n[0] > 100);
    }
}
