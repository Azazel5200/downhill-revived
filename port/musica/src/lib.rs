pub const CANCIONES: usize = 20;
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cancion { pub indice: u32, pub personalizada: u32 }
pub fn lista(cantidad: usize, repetir: bool, mut semilla: u32) -> Option<[Cancion; CANCIONES]> {
    if cantidad > CANCIONES { return None; }
    let mut originales = core::array::from_fn::<_, CANCIONES, _>(|i| i as u32);
    for i in (1..CANCIONES).rev() {
        semilla = semilla.wrapping_mul(1664525).wrapping_add(1013904223);
        originales.swap(i, ((semilla >> 8) as usize) % (i+1));
    }
    Some(core::array::from_fn(|i| {
        if i < cantidad || (repetir && cantidad != 0) {
            Cancion { indice: (i % cantidad) as u32, personalizada: 1 }
        } else {
            Cancion { indice: originales[i-cantidad], personalizada: 0 }
        }
    }))
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test] fn limites() {
        assert!(lista(21, false, 1).is_none());
        assert!(lista(0, true, 1).unwrap().iter().all(|c| c.personalizada == 0));
        assert!(lista(20, false, 1).unwrap().iter().all(|c| c.personalizada == 1));
    }
    #[test] fn repetir() {
        for (i,c) in lista(3,true,1).unwrap().iter().enumerate() {
            assert_eq!(c.indice, (i%3) as u32);
        }
    }
    #[test] fn originales_sin_repetir() {
        let l = lista(5,false,1).unwrap();
        for i in 5..20 { assert_eq!(l[i].personalizada,0); assert!(!l[5..i].contains(&l[i])); }
    }
}
