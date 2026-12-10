//! Decode cover via WIC jadi persegi PBGRA siap Direct2D.
//! Sisi hasil mengikuti ukuran tampil: thumb baris 40-56px ->
//! decode 96, kartu playlist/Featured/Now Playing -> decode 384.
//! Decode 64 buat kartu ~274px (lama) = burem (Mr Wan 15:36 WIB);
//! decode besar buat semua = RAM meledak, jadi bertingkat +
//! cache LRU berbatas. Pola sama dengan decode thumbnail Nomad.
pub struct Cover {
    pub side: u32,
    pub bgra: Vec<u8>,
}

pub fn decode_to(bytes: &[u8], max_side: u32) -> Option<Cover> {
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
        WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom,
        WICDecodeMetadataCacheOnDemand,
    };
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let stream = factory.CreateStream().ok()?;
        stream.InitializeFromMemory(bytes).ok()?;
        let decoder = factory
            .CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
            .ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let (mut w, mut h) = (0u32, 0u32);
        frame.GetSize(&mut w, &mut h).ok()?;
        if w == 0 || h == 0 || w > 8192 || h > 8192 {
            return None;
        }
        let max_side = max_side.clamp(16, 512);
        let short = w.min(h);
        let (tw, th) = if short > max_side {
            (
                ((w as f64 * max_side as f64 / short as f64).round() as u32).max(1),
                ((h as f64 * max_side as f64 / short as f64).round() as u32).max(1),
            )
        } else {
            (w, h)
        };
        let scaler = factory.CreateBitmapScaler().ok()?;
        scaler
            .Initialize(&frame, tw, th, WICBitmapInterpolationModeFant)
            .ok()?;
        let converter = factory.CreateFormatConverter().ok()?;
        converter
            .Initialize(
                &scaler,
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeCustom,
            )
            .ok()?;
        let stride = tw * 4;
        let mut px = vec![0u8; (stride * th) as usize];
        converter.CopyPixels(std::ptr::null(), stride, &mut px).ok()?;
        let side = tw.min(th);
        let (ox, oy) = ((tw - side) / 2, (th - side) / 2);
        let mut out = vec![0u8; (side * side * 4) as usize];
        for row in 0..side {
            let src = (((oy + row) * tw + ox) * 4) as usize;
            let dst = (row * side * 4) as usize;
            out[dst..dst + (side * 4) as usize]
                .copy_from_slice(&px[src..src + (side * 4) as usize]);
        }
        Some(Cover { side, bgra: out })
    }
}

/// Decode gambar landscape (splash) apa adanya, dibatasi kotak
/// max_w x max_h, tanpa crop persegi. Balik (w, h, bgra).
pub fn decode_fit(bytes: &[u8], max_w: u32, max_h: u32) -> Option<(u32, u32, Vec<u8>)> {
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
        WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom,
        WICDecodeMetadataCacheOnDemand,
    };
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let stream = factory.CreateStream().ok()?;
        stream.InitializeFromMemory(bytes).ok()?;
        let decoder = factory
            .CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
            .ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let (mut w, mut h) = (0u32, 0u32);
        frame.GetSize(&mut w, &mut h).ok()?;
        if w == 0 || h == 0 || w > 8192 || h > 8192 {
            return None;
        }
        let scale = (max_w as f64 / w as f64).min(max_h as f64 / h as f64).min(1.0);
        let tw = ((w as f64 * scale).round() as u32).max(1);
        let th = ((h as f64 * scale).round() as u32).max(1);
        let scaler = factory.CreateBitmapScaler().ok()?;
        scaler
            .Initialize(&frame, tw, th, WICBitmapInterpolationModeFant)
            .ok()?;
        let converter = factory.CreateFormatConverter().ok()?;
        converter
            .Initialize(
                &scaler,
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeCustom,
            )
            .ok()?;
        let stride = tw * 4;
        let mut px = vec![0u8; (stride * th) as usize];
        converter.CopyPixels(std::ptr::null(), stride, &mut px).ok()?;
        Some((tw, th, px))
    }
}
