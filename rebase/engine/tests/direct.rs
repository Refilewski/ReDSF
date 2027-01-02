//! The test executable is also the second, headless process. Only loopback.
use dsf::online::{race::Match, Blow, Car, Endpoint, Identity, Room, Snapshot};
use dsf::race::{Gate, Kind};
use std::{io::{Read, Write}, net::TcpStream, process::Command, thread::sleep, time::{Duration, Instant}};

fn car(x: f64) -> Car {
    Car { id: 0, model: 0, paint: 0, lamps: 0, pos: [x, 0., 0.], vel: [10., 0., 0.],
        z: [0., 0., 1.], up: [0., 1., 0.], steer: 0., spin: 0., drives: 62 }
}
fn host() -> Room {
    Room::open(Endpoint::Host("127.0.0.1:0".parse().unwrap()), Identity::active().unwrap()).unwrap()
}
fn write(s: &mut TcpStream, b: &[u8]) {
    s.write_all(&(b.len() as u16).to_le_bytes()).unwrap();
    s.write_all(b).unwrap();
}

#[test]
fn joins() {
    let Ok(a) = std::env::var("REDSF_TEST_LOOPBACK_PORT") else { return };
    let address = ([127, 0, 0, 1], a.parse::<u16>().unwrap()).into();
    let mut r = Room::open(Endpoint::Join(address), Identity::active().unwrap()).unwrap();
    let start = Instant::now();
    loop {
        let cars = r.turn(car(20.), &[]).unwrap();
        if cars.iter().any(|c| c.id == 0 && c.pos[0] >= 5.) && cars.iter().any(|c| c.id == 100 && c.lamps == 4) {
            assert_eq!(r.slot(), Some(1));
            sleep(Duration::from_millis(120));
            return;
        }
        assert!(start.elapsed().as_secs() < 5);
        sleep(Duration::from_millis(5));
    }
}

#[test]
fn two_processes() {
    let mut r = host();
    let mut child = Command::new(std::env::current_exe().unwrap()).args(["--exact", "joins"])
        .env("REDSF_TEST_LOOPBACK_PORT", r.bound().unwrap().port().to_string()).spawn().unwrap();
    let start = Instant::now();
    let mut seen = false;
    loop {
        let police = Car { model: 15, id: 100, lamps: 4, drives: 0, ..car(9.) };
        seen |= r.turn(car(5.), &[police]).unwrap().iter().any(|c| c.id == 1 && c.pos[0] >= 20.);
        if let Some(done) = child.try_wait().unwrap() { assert!(done.success() && seen); break; }
        assert!(start.elapsed().as_secs() < 8);
        sleep(Duration::from_millis(5));
    }
}

#[test]
fn delayed_out_of_order_and_forged() {
    let mut r = host();
    let mut client = TcpStream::connect(r.bound().unwrap()).unwrap();
    client.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    write(&mut client, &Identity::active().unwrap().hello(0));
    let start = Instant::now();
    while r.connected() == 0 {
        r.turn(car(0.), &[]).unwrap();
        assert!(start.elapsed().as_secs() < 3);
    }
    let mut len = [0; 2];
    client.read_exact(&mut len).unwrap();
    let mut reply = vec![0; u16::from_le_bytes(len) as usize];
    client.read_exact(&mut reply).unwrap();
    let slot = Identity::parse(&reply).unwrap().0;
    let mut previous = 0.;
    let mut seen = 0;
    // Lose 100 ms entirely. 150 ms arrives after 200 ms. Delay varies.
    for (ms, pause) in [(0, 30), (50, 55), (200, 125), (150, 5), (250, 45), (300, 55)] {
        let c = Car { id: slot as u32, ..car(ms as f64 / 100.) };
        sleep(Duration::from_millis(pause));
        write(&mut client, &Snapshot { ms, cars: vec![c] }.packet().unwrap());
        for _ in 0..3 {
            for c in r.turn(car(0.), &[]).unwrap() {
                assert!(c.pos[0] >= previous);
                previous = c.pos[0];
                seen += 1;
            }
            sleep(Duration::from_millis(3));
        }
    }
    assert!(previous > 1. && seen >= 10);
    write(&mut client, &Snapshot { ms: 400, cars: vec![car(42.)] }.packet().unwrap());
    for _ in 0..100 {
        r.turn(car(0.), &[]).unwrap();
        if r.connected() == 0 { return; }
        sleep(Duration::from_millis(2));
    }
    panic!("a client was able to send a host car");
}

#[test]
fn same_name_different_bytes() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("online-fixtures");
    let id = |side: &str, data: &[u8]| {
        let dir = here.join(side).join("wheels");
        std::fs::create_dir_all(dir.join("nested")).unwrap();
        std::fs::write(dir.join("nested").join("setup.txt"), data).unwrap();
        Identity::from_mods(&[dsf::mods::Mod { key: "wheels".into(), dir, ..Default::default() }]).unwrap()
    };
    let a = id("host", b"do not send these bytes");
    assert_eq!(a, id("guest", b"do not send these bytes"));
    let b = id("guest", b"do not send these byteS");
    assert!(!String::from_utf8_lossy(&a.hello(0)).contains("do not send"));
    let mut server = Room::open(Endpoint::Host("127.0.0.1:0".parse().unwrap()), a).unwrap();
    let mut client = Room::open(Endpoint::Join(server.bound().unwrap()), b).unwrap();
    for _ in 0..200 {
        server.turn(car(1.), &[]).unwrap();
        assert_eq!(server.connected(), 0);
        if let Err(e) = client.turn(car(2.), &[]) {
            assert!(e.contains("different wheels"), "{e}");
            return;
        }
        sleep(Duration::from_millis(3));
    }
    panic!("mod mismatch was not reported");
}

fn guest(r: &Room) -> Room { Room::open(Endpoint::Join(r.bound().unwrap()), Identity::active().unwrap()).unwrap() }
fn race() -> Match {
    let gates = vec![Gate { at: [0., 0., 50.], heading: 0., wide: 18. }];
    let here = std::array::from_fn(|k| k < 3);
    Match::new(1, Kind::Pure, 4, 226, gates, ([0.; 3], 0.), here).unwrap()
}

/// A host and two guests: all hear of the race, and a blow reaches only the one it is for
#[test]
fn three_rooms_share_a_race_and_blows() {
    let mut h = host();
    let (mut a, mut b) = (guest(&h), guest(&h));
    h.race = Some(race().state);
    let start = Instant::now();
    let blow = |other, x| Blow { other, at: [x, 0., 1.], push: [3000., 0., 0.], mass: 1500. };
    let (mut sent, mut got) = (false, [vec![], vec![], vec![]]);
    while start.elapsed().as_secs() < 5 && !(got[0].len() == 1 && got[2].len() == 2) {
        h.turn(car(5.), &[]).unwrap();
        a.turn(car(10.), &[]).unwrap();
        b.turn(car(15.), &[]).unwrap();
        if !sent && h.seen().iter().flatten().count() == 2 && a.told().is_some() && b.told().is_some() {
            sent = true;
            let (ka, kb) = (a.slot().unwrap(), b.slot().unwrap());
            a.strike(blow(0, 1.));
            a.strike(blow(kb, 2.));
            a.strike(blow(ka, 3.));
            h.strike(blow(kb, 4.));
            assert_eq!(h.seen()[ka as usize].unwrap().car, 62);
        }
        for (r, g) in [&mut h, &mut a, &mut b].into_iter().zip(&mut got) { g.append(&mut r.blows); }
        sleep(Duration::from_millis(3));
    }
    assert!(sent);
    let ka = a.slot().unwrap();
    assert_eq!(got[0].iter().map(|b| (b.other, b.at[0])).collect::<Vec<_>>(), [(ka, 1.)]);
    assert!(got[1].is_empty(), "nobody strikes himself");
    let mut all: Vec<_> = got[2].iter().map(|b| (b.other, b.at[0])).collect();
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    assert_eq!(all, [(ka, 2.), (0, 4.)]);
    assert_eq!(a.told().unwrap().1, &race().state);
    assert!(h.told().is_none(), "the host is told nothing");
    // the race ends: a guest hears that too; the other one leaves and nobody is thrown out
    h.race = None;
    drop(b);
    let start = Instant::now();
    while a.told().is_some() || h.connected() != 1 {
        h.turn(car(5.), &[]).unwrap();
        a.turn(car(10.), &[]).unwrap();
        assert!(start.elapsed().as_secs() < 5);
        sleep(Duration::from_millis(3));
    }
}

/// A guest who strikes somebody far away is not believed, and one who tells of a race is thrown out
#[test]
fn far_blows_and_forged_races() {
    let mut h = host();
    let mut a = guest(&h);
    let start = Instant::now();
    let mut n = 0;
    while n < 60 {
        h.turn(car(500.), &[]).unwrap();
        a.turn(car(10.), &[]).unwrap();
        if h.seen()[1].is_some() && a.slot().is_some() { n += 1; if n == 5 { a.strike(Blow { other: 0, at: [0.; 3], push: [3000., 0., 0.], mass: 1500. }); } }
        assert!(h.blows.is_empty());
        assert!(start.elapsed().as_secs() < 5);
        sleep(Duration::from_millis(3));
    }
    let mut client = TcpStream::connect(h.bound().unwrap()).unwrap();
    write(&mut client, &Identity::active().unwrap().hello(0));
    let start = Instant::now();
    while h.connected() < 2 { h.turn(car(0.), &[]).unwrap(); let _ = a.turn(car(1.), &[]); assert!(start.elapsed().as_secs() < 5); }
    write(&mut client, &[3, 0, 0, 0, 0, 0]);
    while h.connected() == 2 { h.turn(car(0.), &[]).unwrap(); let _ = a.turn(car(1.), &[]); assert!(start.elapsed().as_secs() < 8); }
    assert_eq!(h.connected(), 1);
}
