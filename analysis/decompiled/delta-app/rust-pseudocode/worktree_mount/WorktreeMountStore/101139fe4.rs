// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::WorktreeMountStore>::wait_for_external_claims::<futures_util::future::ready::Ready<core::result::Result<(), alloc::sync::Arc<anyhow::Error>>>>
// Address: 0x101139fe4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMse_Cs22YO9kUvf1T_14worktree_mountNtB6_18WorktreeMountStore24wait_for_external_claimsINtNtNtCsbUEgOCc5a7I_12futures_util6future5ready5ReadyINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEECs8hsSsqM5tuH_9delta_app(mut a0: *mut (), mut a1: u64, mut a2: u64)
{
  let mut v1: *mut u64; // x8
  let mut v2: *mut struct_16; // x0
  let mut v3: i64; // x21
  let mut v4: i64; // x22
  let mut v5: [u8; 16]; // x1:x0
  
  v3 = *((a0 as i64 + 0x108) as *mut i64);
  if *((v3 + 0x10) as *mut i64) == 0 {
    *((v3 + 0x10) as *mut u64) = 0xffffffffffffffff;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_16;
    if v2 != core::ptr::null_mut__ {
      (*v2).field_0x0 = a1;
      (*v2).field_0x8 = a2;
      v5 = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputINtNtB1g_6result6ResultuINtNtB1M_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEL_EEE3newCs8hsSsqM5tuH_9delta_app(v2,0x10957f558);
      v4 = *((v3 + 0x28) as *mut i64);
      if v4 == *((v3 + 0x18) as *mut i64) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEE8grow_oneCs8hsSsqM5tuH_9delta_app(v3 + 0x18);
      }
      v1 = (*((v3 + 0x20) as *mut i64) + v4 * 0x10) as *mut u64;
      *v1 = SUB168(v5,0);
      v1[1] = SUB168(v5,8);
      *((v3 + 0x28) as *mut i64) = v4 + 1;
      *((v3 + 0x10) as *mut i64) = *((v3 + 0x10) as *mut i64) + 1;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109580010); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
