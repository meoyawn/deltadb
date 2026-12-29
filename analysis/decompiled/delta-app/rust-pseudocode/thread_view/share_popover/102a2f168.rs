// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::share_popover::ShareVisibility>::label
// Address: 0x102a2f168; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs8IpwkmZUuEM_11thread_view13share_popoverNtB5_15ShareVisibility5label(mut a0: u64, mut a1: u8, mut a2: i64, mut a3: u64) // return-dupe
{
  let mut v1: i64; // stack - 0x58 | x1
  let mut v2: i64; // stack - 0x48 | x1
  let mut v3: *mut i64; // stack - 0x30 | x9
  let mut v4: u64; // stack - 0x50 | x2
  let mut v5: u64; // stack - 0x40 | x19
  let mut v6: u64; // stack - 0x38 | x1
  let mut v7: *mut *const (); // stack - 0x28
  
  if a1 == b'\0' {
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(0x107e54065,0x13); // tail-call
    return;
  }
  if a1 != 0x1 {
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(0x107e54095,0x14); // tail-call
    return;
  }
  if a2 == 0 {
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(0x107e54078,0x1d); // tail-call
    return;
  }
  v3 = &mut v1;
  v7 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
  v1 = a2;
  v4 = a3;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v2,0x10939c7c3,&mut v3);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,v5,v6);
  if v2 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v2,1);
  return;
}
