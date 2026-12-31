#[cfg(test)]
mod outcome_tests {
    use super::*;

    #[test]
    fn completed_activity_returns_to_free_drive() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut m = NativeMissions::new(Path::new(&game)).unwrap();
        m.start("ChaseActivity1").unwrap();
        let (pos, heading, _) = m.spawn().unwrap().unwrap();
        m.vm.execute(b"local _,i=next(challengeSystem.instances); progressionSystem.challengeComplete(i)", "complete activity").unwrap();
        for _ in 0..400 { m.step(1./120., pos, heading, 0., 0.).unwrap(); }
        assert!(m.active.is_none());
        assert_eq!(m.take_notice().unwrap().as_deref(), Some("Mission complete"));
    }

    #[test]
    fn original_result_callbacks_advance_and_retry() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut m = NativeMissions::new(Path::new(&game)).unwrap();
        m.start("Exposition 01 Forty Adam Thirty").unwrap();
        let (pos, heading, _) = m.spawn().unwrap().unwrap();
        m.vm.execute(b"local _,i=next(challengeSystem.instances); localPlayer.challenge.endScreen(nil,{callback=function() progressionSystem.challengeComplete(i) end})", "complete result").unwrap();
        for _ in 0..140 { m.step(1./120.,pos,heading,0.,0.).unwrap(); }
        assert_eq!(m.take_notice().unwrap().as_deref(), Some("Mission complete"));
        for _ in 0..400 { m.step(1./120.,pos,heading,0.,0.).unwrap(); }
        assert_eq!(m.active.as_deref(), Some("Exposition pre crash chase"));
        m.vm.execute(b"local _,i=next(challengeSystem.instances); localPlayer.challenge.endScreen(nil,{callback=function() progressionSystem.challengeFailed(i) end})", "fail result").unwrap();
        for _ in 0..140 { m.step(1./120.,pos,heading,0.,0.).unwrap(); }
        assert_eq!(m.take_notice().unwrap().as_deref(), Some("Mission failed - retrying"));
        let mut restarted = false;
        for _ in 0..400 {
            if m.step(1./120.,pos,heading,0.,0.).unwrap().as_deref() == Some("Exposition pre crash chase") {
                restarted = true;
            }
        }
        assert!(restarted, "retry must synchronize the game vehicle");
        m.vm.execute(b"local _,i=next(challengeSystem.instances); assert(i and i.challenge.name=='Exposition pre crash chase')", "retry result").unwrap();
    }
}
