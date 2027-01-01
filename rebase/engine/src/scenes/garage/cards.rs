//! Picture1 -> UIDL -> SPOL -> SPOI. Keep only the index until a car is visible.
//! The camera, all twenty holders, card dimensions and travel come from ItemBrowser.
use super::*;
use crate::math::{V3, add, sub};

pub(super) struct Cards {
    file: Pack,
    by_name: HashMap<u32, Entry>,
    offsets: Vec<(V3, V2)>,
    fov: f64,
    pub position: f64,
}

impl Cards {
    pub fn open(game: &Path, book: &Book) -> Res<Self> {
        let file = Pack::open(&game.join("Install/gui.sp"))?;
        let root = crate::pack::root(&file)?;
        let index = root.iter().find(|e| e.is("SSIC")).ok_or("no card index")?.down(&file, &["NONR"])?;
        let names = index.down(&file, &["UIDL"])?.read(&file)?;
        let order = index.down(&file, &["SPOL"])?.read(&file)?;
        let ids: HashMap<_,_> = order[4..].chunks_exact(8).zip(root.iter().filter(|e| e.is("SPOI")))
            .map(|(i,e)| (u64_(i,0), *e)).collect();
        let by_name = names[4..].chunks_exact(12).filter_map(|r| Some((u32_(r,0), *ids.get(&u64_(r,4))?))).collect();
        let b = &book.block;
        let page = book.address("ItemBrowser")?;
        let mut objects = HashMap::new();
        for (i,&mark) in b.marks.iter().enumerate() {
            let at = i*4;
            if mark > 1 && matches!(b.kind(at), "CObjectCamera" | "CObjectSprite3D") && b.ptr(at+16) == Some(page) {
                objects.insert(b.text(b.ptr(at+4)), at);
            }
        }
        let fov = b.f(*objects.get("Cam").ok_or("no garage camera")? + 0x9c);
        let mut offsets = vec![];
        while let Some(&o) = objects.get(&format!("Spr3D.Spr{}", offsets.len()+1)) {
            let pos = b.need(o+0x74)? + 52;
            let size = b.need(o+0x9c)? + 4;
            offsets.push((std::array::from_fn(|i| b.f(pos+i*4)), [b.f(size), b.f(size+4)]));
        }
        if offsets.len() < 2 || !(0.1..3.).contains(&fov) { return Err("invalid garage camera or card slots".into()); }
        Ok(Self { file, by_name, offsets, fov, position: 0. })
    }

    pub(super) fn image(&self, name: &str) -> Res<Option<(u64, Dds)>> {
        let Some(e) = self.by_name.get(&font_number(name)) else { return Ok(None) };
        let t = e.down(&self.file, &["MDXN", "DRSP", "TEXC"])?;
        Ok(Some((u64_(&t.down(&self.file, &["UIDC"])?.read(&self.file)?,0),
            Dds { bytes: t.down(&self.file, &["DXTC"])?.read(&self.file)?.into_owned() })))
    }

    pub fn layout(&mut self, stage: &mut Stage, cars: &[u32], media: &media::Media, at: usize, dt: f64) -> Res<Sheet> {
        let mut out = Sheet::default();
        if cars.is_empty() { return Ok(out); }
        let end = stage.page.scenes["vehicleSelect"].last;
        let slots = self.offsets.len();
        let travel = end / (slots - 1) as f64;
        let step = (at as f64 - self.position).clamp(-dt * 60. / travel, dt * 60. / travel);
        self.position += step;
        let first = (self.position.floor() as usize).saturating_sub(2).min(cars.len().saturating_sub(slots));
        let frame = (self.position - first as f64) * travel;
        stage.set("vehicleSelect", frame);
        let sample = |name: &str, ch| stage.value("vehicleSelect", name, ch).unwrap_or_default();
        let eye: V3 = std::array::from_fn(|i| sample("Cam",14+i as u32));
        let angles: V3 = std::array::from_fn(|i| sample("Cam",23+i as u32));
        let focus = TALL / (2. * (self.fov * 0.5).tan());
        let project = |point: V3| {
            let mut p = sub(point,eye);
            for (a,b,i) in [(0,2,1),(1,2,0),(0,1,2)] {
                let (s,c) = (angles[i] * if i == 1 { 1. } else { -1. }).sin_cos();
                (p[a],p[b]) = (c*p[a]-s*p[b],s*p[a]+c*p[b]);
            }
            (p[2] > 0.1).then(|| [(WIDE*0.5 + focus*p[0]/p[2]) as f32, (TALL*0.5 - focus*p[1]/p[2]) as f32])
        };
        let mut pictures = vec![];
        for (j,&car) in cars.iter().skip(first).take(slots).enumerate().rev() {
            let Some(name) = media.labels.get(&car).and_then(|l| l.card.as_deref()) else { continue };
            let holder = format!("Null3D{}",j+1);
            let origin = std::array::from_fn(|i| sample(&holder,14+i as u32));
            let (offset,[w,h]) = self.offsets[j];
            let base = add(origin,offset,1.);
            let points = [[0.,h,0.],[w,h,0.],[0.;3],[w,0.,0.]].map(|v| project(add(base,v,1.)));
            let [Some(a),Some(b),Some(c),Some(d)] = points else { continue };
            let points = [a,b,c,d];
            if points.iter().all(|p| p[0] < 0. || p[0] > WIDE as f32) { continue; }
            let uid = (1u64<<63) | car as u64;
            if !stage.page.pictures.contains_key(&uid) {
                let Some((_,image)) = self.image(name)? else { continue };
                pictures.push((uid,image));
            }
            let from = out.corners.len();
            for q in [0,1,2,2,1,3] {
                let [x,y] = points[q];
                out.corners.push([x,y,(q&1) as f32,(q>>1) as f32,1.,1.,1.,1.]);
            }
            out.draws.push(Draw { from, n:6, uid:Some(uid), ..Default::default() });
        }
        if !pictures.is_empty() { Arc::make_mut(&mut stage.page.pictures).extend(pictures); }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn garage_card_lookup_and_travel() {
        let Ok(game) = crate::data::need_game() else { return };
        let book = Book::open(&game,"TakeARide","TakeARide").unwrap();
        let cards = Cards::open(&game,&book).unwrap();
        assert_eq!((cards.by_name.len(),cards.offsets.len()),(921,20));
        let (_, d) = cards.image("dodge_challanger").unwrap().unwrap();
        assert_eq!((d.w(),d.h()),(512,256));
        let mut page = Stage::new(book.page("ItemBrowser").unwrap());
        page.set("vehicleSelect",280.);
        assert_eq!(page.value("vehicleSelect","Null3D20",14),Some(0.));
    }
}
