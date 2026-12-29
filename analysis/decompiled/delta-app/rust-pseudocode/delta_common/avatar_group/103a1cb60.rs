// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::avatar_group::AvatarGroup>::tooltip::<(&str, usize)>
// Address: 0x103a1cb60; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs_NtCs5yj3heXl1W2_12delta_common12avatar_groupNtB5_11AvatarGroup7tooltipTRejEEB7_(mut a0: *mut (), mut a1: *mut (), mut a2: *mut u64, mut a3: *mut u64)
{
  let mut v1: u64; // x24
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: *mut i64; // x8
  let mut v4: *mut u64; // x0 | x22
  let mut v5: u64; // x25
  let mut v6: i64; // x26
  let mut v7: u64; // q0 | x23
  
  v7 = *a2;
  v1 = a2[1];
  v5 = a2[2];
  if *((a1 as i64 + 0x110) as *mut i64) != -1 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs5yj3heXl1W2_12delta_common(a1 as i64 + 0xe8);
    v6 = *((a1 as i64 + 0x120) as *mut i64);
    if v6 != 0 {
      v4 = (*((a1 as i64 + 0x118) as *mut i64) + 0x40) as *mut u64;
      loop {
        if v4[-8] != -2 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemEBF_(&mut v4[-8]);
        }
        if 0x19 <= *(&mut v4[-4] as *mut u8) {
          v3 = v4[-3] as *mut i64;
          v2 = *v3;
          *v3 = v2 + -1;
          LORelease();
          if v2 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v4[-3]);
          }
        }
        if *(&mut v4[-1] as *mut u8) != 0xff && 0x18 < *(&mut v4[-1] as *mut u8) {
          v2 = *(*v4 as *mut i64);
          *(*v4 as *mut i64) = v2 + -1;
          LORelease();
          if v2 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v4);
          }
        }
        v4 = &mut v4[10];
        v6 -= 1;
        if !(v6 != 0) {
          break;
        }
      }
    }
    if *((a1 as i64 + 0x110) as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a1 as i64 + 0x118) as *mut u64),*((a1 as i64 + 0x110) as *mut i64) * 0x50,8);
    }
  }
  *((a1 as i64 + 0xe8) as *mut u8) = 5;
  *((a1 as i64 + 0xf0) as *mut u64) = v5;
  *((a1 as i64 + 0xf8) as *mut u8) = 0x18;
  *((a1 as i64 + 0x100) as *mut u64) = v7;
  *((a1 as i64 + 0x108) as *mut u64) = v1;
  v7 = a3[1];
  *((a1 as i64 + 0x110) as *mut u64) = *a3;
  *((a1 as i64 + 0x118) as *mut u64) = v7;
  *((a1 as i64 + 0x120) as *mut u64) = a3[2];
  memcpy(a0,a1,0x130); // tail-call
  return;
}
