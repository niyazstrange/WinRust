use super::*;

/// PCI-адрес (шина, устройство, функция) адаптера с данным LUID через D3DKMT: то же число, что SetupAPI даёт
/// для устройства.
pub(super) fn adapter_address(luid: (u32, i32)) -> Option<(u32, u32, u32)> {
    #[repr(C)]
    struct Address { bus: u32, device: u32, function: u32 }
    unsafe {
        let mut open = OpenFromLuid { low: luid.0, high: luid.1, handle: 0 };
        if D3DKMTOpenAdapterFromLuid(&mut open) != 0 {
            return None;
        }
        let mut a = Address { bus: 0, device: 0, function: 0 };
        let mut q = QueryInfo { handle: open.handle, ty: 6 /*KMTQAITYPE_ADAPTERADDRESS*/, data: &mut a as *mut _ as *mut c_void, size: std::mem::size_of::<Address>() as u32 };
        let ok = D3DKMTQueryAdapterInfo(&mut q) == 0;
        let mut h = open.handle;
        D3DKMTCloseAdapter(&mut h);
        ok.then_some((a.bus, a.device, a.function))
    }
}

/// Адрес-заглушка, который D3DKMT возвращает адаптеру без физического PCI-устройства (#4138).
pub(super) const SENTINEL_ADDRESS: (u32, u32, u32) = (0xFFFF_FFFF, 0xFFFF, 0xFFFF);

/// Реальный PCI-адрес: заглушка — это отсутствие адреса, а не адрес.
pub(super) fn valid_address(address: Option<(u32, u32, u32)>) -> Option<(u32, u32, u32)> {
    address.filter(|a| *a != SENTINEL_ADDRESS)
}
