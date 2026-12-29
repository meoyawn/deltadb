// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::avatar_group::AvatarGroup>::tooltip::<gpui::window::ElementId>
// Address: 0x103a1ca24; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs_NtCs5yj3heXl1W2_12delta_common12avatar_groupNtB5_11AvatarGroup7tooltipNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdEB7_(mut a0: *mut (), mut a1: *mut (), mut a2: *mut struct_47, mut a3: *mut [u8; 16])
{
  let mut v1: i64; // tmp_ldxn | x8
  let mut v2: u64; // d0 | stack - 0x60 | x8
  let mut v3: u64; // q1 | stack - 0x48 | x8
  let mut v4: *mut i64; // x8
  let mut v5: *mut u64; // x0 | x21
  let mut v6: i64; // x23
  let mut v7: u64; // d0 | stack - 0x80
  let mut v8: [u8; 16]; // q0 | stack - 0x58
  let mut v9: u64; // q0 | stack - 0x78
  let mut v10: [u8; 16]; // q1 | stack - 0x70
  let mut v11: u64; // d1 | stack - 0x70
  let mut v12: u64; // q1 | stack - 0x68
  let mut v13: u64; // q0 | stack - 0x58
  let mut v14: u64; // d1 | stack - 0x50
  
  v7 = (*a2).field_0x0;
  v9 = (*a2).field_0x8;
  v10 = *&mut (*a2).field_0x10;
  v2 = (*a2).field_0x20;
  v8 = *a3;
  v3 = *(a3[1] as *mut u64);
  if *((a1 as i64 + 0x110) as *mut i64) != -1 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs5yj3heXl1W2_12delta_common(a1 as i64 + 0xe8);
    v6 = *((a1 as i64 + 0x120) as *mut i64);
    if v6 != 0 {
      v5 = (*((a1 as i64 + 0x118) as *mut i64) + 0x40) as *mut u64;
      loop {
        if v5[-8] != -2 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemEBF_(&mut v5[-8]);
        }
        if 0x19 <= *(&mut v5[-4] as *mut u8) {
          v4 = v5[-3] as *mut i64;
          v1 = *v4;
          *v4 = v1 + -1;
          LORelease();
          if v1 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v5[-3]);
          }
        }
        if *(&mut v5[-1] as *mut u8) != 0xff && 0x18 < *(&mut v5[-1] as *mut u8) {
          v1 = *(*v5 as *mut i64);
          *(*v5 as *mut i64) = v1 + -1;
          LORelease();
          if v1 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v5);
          }
        }
        v5 = &mut v5[10];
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
  v11 = SUB168(v10,0);
  v12 = SUB168(v10,8);
  *((a1 as i64 + 0xe8) as *mut u64) = v7;
  *((a1 as i64 + 0xf0) as *mut u64) = v9;
  *((a1 as i64 + 0xf8) as *mut u64) = v11;
  *((a1 as i64 + 0x100) as *mut u64) = v12;
  v13 = SUB168(v8,0);
  v14 = SUB168(v8,8);
  *((a1 as i64 + 0x108) as *mut u64) = v2;
  *((a1 as i64 + 0x110) as *mut u64) = v13;
  *((a1 as i64 + 0x118) as *mut u64) = v14;
  *((a1 as i64 + 0x120) as *mut u64) = v3;
  memcpy(a0,a1,0x130); // tail-call
  return;
}
