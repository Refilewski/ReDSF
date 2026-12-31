#[cfg(test)]
mod qualified_catalog_tests {
    use super::*;

    #[test]
    fn qualified_cards_switch_to_their_own_package() {
        let Some(game) = std::env::var_os("DSF_GAME_DIR") else { return };
        let mut m = NativeMissions::new(Path::new(&game)).unwrap();
        let (names, _) = m.catalog_names().unwrap();
        assert_eq!(names.len(), 180);
        let chapter_suffix = " [scriptschapter1]";
        let tutorial_suffix = " [scriptstutorials]";
        let (chapter, tutorial, original) = names.iter().find_map(|chapter| {
            let original = chapter.strip_suffix(chapter_suffix)?;
            let tutorial = names.iter().find(|n| n.strip_suffix(tutorial_suffix) == Some(original))?;
            Some((chapter.clone(), tutorial.clone(), original.to_owned()))
        }).expect("a card shared by the chapter and tutorial packages");
        for (name, package) in [(&chapter, "chapter1"), (&tutorial, "tutorials"), (&chapter, "chapter1")] {
            m.start(name).unwrap();
            assert_eq!(m.active.as_deref(), Some(original.as_str()));
            let quoted = original.bytes().map(|b| format!("\\{b:03}")).collect::<String>();
            let check = format!(
                "local _,c=next(challengeSystem.instances or {{}}); assert(c and c.challenge.name=='{quoted}'); assert(g_currentModePackage:lower()=='{package}')"
            );
            m.vm.execute(check.as_bytes(), "check qualified card package").unwrap();
        }
    }
}
