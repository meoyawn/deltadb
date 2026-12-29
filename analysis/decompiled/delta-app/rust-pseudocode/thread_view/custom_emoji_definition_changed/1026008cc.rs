// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::custom_emoji_definition_changed
// Address: 0x1026008cc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view31custom_emoji_definition_changed(mut a0: *mut [u8; 16]) -> u64
{
  let mut v1: u64; // d0 | stack - 0x70 | x8
  let mut v2: [u8; 16]; // q0 | stack - 0x50 | x21 | x8
  let mut v3: i64; // tmp_ldxn | x8
  let mut v4: u64; // x0 | x20
  let mut v5: u64; // stack - 0x48 | x1 | x21
  let mut v6: *mut [u8; 16]; // x0 | x19 | x8 | x9
  let mut v7: *mut u64; // sp | x8
  let mut v8: u64; // x22
  let mut v9: *mut i64; // q0 | stack - 0x68 | x8
  let mut v10: u64; // stack - 0x60 | x8
  let mut v11: u64; // stack - 0x40 | x1 | x8
  
  v7 = &mut v1;
  v8 = *(*a0 as *mut u64);
  v3 = 3;
  if 3 <= v8 {
    v3 = v8 - 3;
  }
  if 2 <= v3 { // branch-flip
    if v3 != 2 {
      v6 = a0;
      /* kuna: unstructured goto to label_102600954 */ panic!("kuna: unstructured goto to label_102600954");
    }
    v1 = *((*a0 as i64 + 8) as *mut u64);
    v9 = *(a0[1] as *mut *mut i64);
    v4 = *(a0[1] as *mut u64);
    v10 = *(&mut a0[1][8] as *mut u64);
    v2._0_16_ = a0[2];
    v11 = *(a0[3] as *mut u64);
    v5 = *(&mut a0[1][8] as *mut u64);
    if __RNCNvCs8IpwkmZUuEM_11thread_view31custom_emoji_definition_changed0B3_(v4,v5) & 1 != 0 { // branch-flip
      v4 = 1;
    }
    else {
      v4 = __RNCNvCs8IpwkmZUuEM_11thread_view31custom_emoji_definition_changed0B3_(*(&mut a0[2][8] as *mut u64),*(a0[3] as *mut u64));
    }
    v3 = *(v2._8_8_ as *mut i64);
    *(v2._8_8_ as *mut i64) = v3 + -1;
    LORelease();
    if v3 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v2 as u64 | 8);
    }
    v3 = *v9;
    *v9 = v3 + -1;
    LORelease();
    if v3 != 1 {
      /* kuna: unstructured goto to label_1026009f8 */ panic!("kuna: unstructured goto to label_1026009f8");
    }
  }
  else {
    v6 = (*a0 as i64 + 8) as *mut [u8; 16];
// label_102600954:
    v2._0_16_ = *v6;
    v11 = *(v6[1] as *mut u64);
    v5 = v2._8_8_;
    v4 = __RNCNvCs8IpwkmZUuEM_11thread_view31custom_emoji_definition_changed0B3_(v2._8_8_,v11);
    v3 = *(v5 as *mut i64);
    *(v5 as *mut i64) = v3 + -1;
    LORelease();
    if v3 != 1 {
      /* kuna: unstructured goto to label_1026009f8 */ panic!("kuna: unstructured goto to label_1026009f8");
    }
    v7 = v2 as *mut u8;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v7 as u64 | 8);
// label_1026009f8:
  if v8 <= 2 {
    if (a0[1][8] != b'\0' && (2 <= *(a0[4] as *mut u64))) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a0[2] as *mut u64),*(a0[4] as *mut u64) << 5,8);
    }
    if (a0[4][8] != b'\0' && (2 <= *(a0[7] as *mut u64))) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a0[5] as *mut u64),*(a0[7] as *mut u64) << 5,8);
    }
  }
  return v4;
}
