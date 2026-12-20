use super::{drawRect, drawText};
use core::ffi::CStr;

const BG: u32 = 0x10141EF5;
const BAND: u32 = 0x1B2230FF;
const TRACK: u32 = 0x354154FF;
const WHITE: u32 = 0xF4F7FCFF;
const MINT: u32 = 0x5BF0C0FF;
const BLUE: u32 = 0x80B8FFFF;
const SOFT: u32 = 0xB4C3D8FF;
const RED: u32 = 0xFF7B85FF;
const GOLD: u32 = 0xFFC06AFF;
// Scale all drawing in virtual panel units, anchored at the original right edge.
const HUD_SCALE: f32 = 0.8;
const SX: f32 = HUD_SCALE / 1600.;
const SY: f32 = HUD_SCALE / 900.;
const X: f32 = 0.96875 - 390. * SX;
const Y: f32 = 0.072;
unsafe fn rect(x: f32, y: f32, w: f32, h: f32, c: u32) {
    drawRect(X + x * SX, Y + y * SY, w * SX, h * SY, c);
}
unsafe fn text(s: &CStr, x: f32, y: f32, size: f32, c: u32, align: i32) {
    drawText(s.as_ptr(), X + x * SX, Y + y * SY, size * SY, c, align);
}
unsafe fn percent(v: i32, decimal: bool, signed: bool, y: f32, c: u32) {
    let mut b = [0u8; 12];
    let mut n = 0;
    if signed && v != 0 {
        b[n] = if v < 0 { b'-' } else { b'+' };
        n += 1;
    }
    let v = v.unsigned_abs().min(1000);
    let whole = v / 10;
    if whole >= 100 {
        b[n] = b'1';
        n += 1;
    }
    if whole >= 10 {
        b[n] = 48 + (whole / 10 % 10) as u8;
        n += 1;
    }
    b[n] = 48 + (whole % 10) as u8;
    n += 1;
    if decimal {
        b[n] = b',';
        b[n + 1] = 48 + (v % 10) as u8;
        n += 2;
    }
    b[n] = b'%';
    drawText(b.as_ptr().cast(), X + 370. * SX, Y + y * SY, 16. * SY, c, 2);
}
unsafe fn bar(label: &CStr, y: f32, amount: i32, signed: bool, color: u32, online: bool) {
    text(label, 18., y, 16., WHITE, 0);
    rect(135., y + 6., 151., 7., TRACK);
    if online {
        let amount = amount.clamp(-1000, 1000);
        let origin = if signed { 210.5 } else { 135. };
        let extent = amount as f32 * if signed { 0.0755 } else { 0.151 };
        if extent != 0. {
            rect(origin + extent.min(0.), y + 6., extent.abs(), 7., color);
        }
        percent(amount, true, signed, y, color);
    } else {
        text(c"—", 370., y, 16., SOFT, 2);
    }
    if signed {
        rect(210., y + 3., 1., 13., WHITE);
    }
}
pub unsafe fn panel(a: &[i32; 7], live: bool, clutch: bool, comp: i32, center: i32, saved: bool) {
    rect(0., 0., 390., 548., BG);
    rect(0., 0., 390., 77., BAND);
    rect(0., 0., 5., 77., MINT);
    text(c"G29", 17., 9., 29., WHITE, 0);
    text(c"DRIVING FORCE", 90., 21., 13., SOFT, 0);
    text(c"Painel de direção  /  shiido-dev", 18., 48., 14., SOFT, 0);
    if live {
        text(c"AO VIVO", 370., 18., 14., MINT, 2);
    } else {
        text(c"SEM SINAL", 370., 18., 14., GOLD, 2);
    }
    text(c"F3   Fechar", 370., 47., 14., SOFT, 2);
    text(c"DIREÇÃO", 18., 91., 13., MINT, 0);
    bar(c"Volante", 114., a[1] * 1000 / 32767, true, BLUE, live);
    bar(c"Saída", 143., a[2] * 1000 / 32767, true, MINT, live);
    rect(20., 176., 350., 1., TRACK);
    text(c"PEDAIS", 18., 188., 13., MINT, 0);
    bar(c"Acelerador", 211., a[3] * 1000 / 32767, false, MINT, live);
    bar(c"Freio", 240., a[4] * 1000 / 32767, false, RED, live);
    bar(
        c"Embreagem",
        269.,
        (32767 - a[5]) * 1000 / 65535,
        false,
        BLUE,
        clutch,
    );
    rect(0., 306., 390., 94., BAND);
    text(c"ALAVANCA", 18., 318., 13., SOFT, 0);
    let names = [c"1", c"2", c"3", c"4", c"5", c"6", c"R"];
    let mut selected = if live && a[6] == 0 { c"N" } else { c"—" };
    rect(169., 351., 174., 3., TRACK);
    for j in 0..4 {
        let top = if j == 3 { 352. } else { 334. };
        rect(169. + 58. * j as f32, top, 3., 372. - top, TRACK);
    }
    for (j, label) in names.iter().enumerate() {
        let active = live && a[6] == 1 << j;
        if active {
            selected = label;
        }
        let x = 170. + 58. * (j / 2) as f32;
        let y = if j % 2 == 0 && j != 6 { 331. } else { 374. };
        rect(x - 14., y - 14., 28., 28., if active { MINT } else { BG });
        text(label, x, y - 10., 16., if active { BG } else { WHITE }, 1);
    }
    text(selected, 18., 339., 42., MINT, 0);
    text(c"AJUSTE EM TEMPO REAL", 18., 416., 13., MINT, 0);
    text(c"Compensação", 18., 441., 16., WHITE, 0);
    text(c"PgDn / PgUp   (- / +)", 218., 443., 12., SOFT, 1);
    percent(comp * 10, false, false, 441., MINT);
    text(c"Zona central", 18., 473., 16., WHITE, 0);
    text(c"Num -  /  Num +", 213., 475., 14., SOFT, 1);
    percent(center, true, false, 473., MINT);
    rect(0., 510., 390., 38., BAND);
    if saved {
        text(c"Ajustes salvos automaticamente", 18., 520., 14., SOFT, 0);
    } else {
        text(c"Ajuste aplicado, mas não salvo", 18., 520., 14., GOLD, 0);
    }
}

pub unsafe fn mode(manual: bool, gear: u32, warning: u32) {
    rect(0., 548., 390., 65., BG);
    text(c"M   Câmbio", 18., 556., 15., WHITE, 0);
    let active = match gear {
        1 => c"Manual   /   1",
        2 => c"Manual   /   2",
        3 => c"Manual   /   3",
        4 => c"Manual   /   4",
        5 => c"Manual   /   5",
        6 => c"Manual   /   6",
        7 => c"Manual   /   R",
        _ => c"Manual   /   N",
    };
    text(
        if manual { active } else { c"Automático" },
        370.,
        556.,
        16.,
        MINT,
        2,
    );
    let hint = match warning {
        1 => c"Pressione a embreagem para engatar",
        2 => c"Inversão   /   Freando até parar",
        3 => c"Redução   /   Freio-motor ativo",
        4 => c"API de veículo indisponível",
        5 => c"Aguardando sinal do G29",
        6 => c"Solte o acelerador para trocar o modo",
        7 => c"Sente-se no banco do motorista",
        _ if manual => c"Simulação H   /   Embreagem acima de 70%",
        _ => c"M ativa o modo manual simulado",
    };
    text(
        hint,
        18.,
        583.,
        14.,
        if warning == 0 { SOFT } else { GOLD },
        0,
    );
}

pub unsafe fn engine(rpm: i32, stalled: bool, online: bool, limiting: bool, overrun: bool) {
    rect(0., 613., 390., 39., BAND);
    if !online {
        text(c"Aguardando sinal dos pedais", 18., 623., 15., GOLD, 0);
        return;
    }
    if stalled {
        text(
            c"Motor apagado   /   Embreagem a fundo",
            18.,
            623.,
            15.,
            RED,
            0,
        );
        return;
    }
    let r = rpm.clamp(0, 8500) as u32;
    if overrun {
        text(c"SOBREGIRO", 18., 623., 15., RED, 0);
    } else if limiting {
        text(c"CORTE", 18., 623., 15., RED, 0);
    } else {
        text(c"RPM simulado", 18., 623., 15., SOFT, 0);
    }
    rect(135., 629., 151., 7., TRACK);
    if r > 0 {
        rect(
            135.,
            629.,
            151. * r.min(6800) as f32 / 6800.,
            7.,
            if r < 600 || r >= 6700 || limiting {
                RED
            } else if r >= 5700 {
                GOLD
            } else {
                MINT
            },
        );
    }
    let digits = [
        48 + (r / 1000) as u8,
        48 + ((r / 100) % 10) as u8,
        48 + ((r / 10) % 10) as u8,
        48 + (r % 10) as u8,
        0,
    ];
    let offset = if r >= 1000 {
        0
    } else if r >= 100 {
        1
    } else if r >= 10 {
        2
    } else {
        3
    };
    drawText(
        digits.as_ptr().add(offset).cast(),
        X + 370. * SX,
        Y + 623. * SY,
        16. * SY,
        WHITE,
        2,
    );
}
pub unsafe fn stall_alert() {
    rect(0., 0., 390., 63., BG);
    rect(0., 0., 5., 63., RED);
    text(c"Motor apagado", 18., 6., 17., RED, 0);
    text(
        c"Solte o acelerador e pise fundo na embreagem",
        18.,
        32.,
        14.,
        WHITE,
        0,
    );
}

pub unsafe fn limit_alert(overrun: bool) {
    rect(0., 0., 208., 38., BG);
    rect(0., 0., 5., 38., RED);
    text(
        if overrun {
            c"SOBREGIRO"
        } else {
            c"CORTE   /   6.800 RPM"
        },
        15.,
        8.,
        16.,
        RED,
        0,
    );
}
