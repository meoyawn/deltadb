// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::thread_connectivity::history_label
// Address: 0x10293a994; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view19thread_connectivity13history_label(mut a0: *mut u64, mut a1: *mut struct_72, mut a2: *mut struct_72, mut a3: *mut struct_119)
{
  let mut v1: i64; // x17
  let mut v2: u64; // x9
  let mut v3: i64; // x13
  let mut v4: u64; // x10
  let mut v5: u64; // x12
  let mut v6: u64; // tmp
  let mut v7: u64; // x16
  let mut v8: *mut u32; // x0
  let mut v9: i64; // x11
  let mut v10: u8; // b0 | d0 | h0 | s0 | w14
  let mut v11: u64; // x15
  let mut v12: u64; // d2
  
  v2 = (*a1).field_0x0;
  v4 = (*a1).field_0x8;
  if v4 == (*a2).field_0x8 && v2 == (*a2).field_0x0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
    if v8 != core::ptr::null_mut__ {
      *(&mut v8[1] as *mut u16) = 0x6461;
      *v8 = 0x65726854;
      *a0 = 6;
      a0[1] = v8 as u64;
      a0[2] = 6;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if (*a3).field_0x18 != 0 {
    v9 = 0;
    v11 = (v4 ^ (((v2 * 0x517cc1b727220a95) as u64) >> 0x3b | v2 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v3 = (*a3).field_0x0;
    v5 = (*a3).field_0x8;
    v10 = (v11 >> 0x39) as u8;
    v11 &= v5;
    v12 = *((v3 + v11) as *mut u64);
    v7 = CONCAT17(-(((v12 as u64) >> 0x38) as u8 == v10),CONCAT16(-(((v12 as u64) >> 0x30) as u8 == v10),CONCAT15(-(((v12 as u64) >> 0x28) as u8 == v10),CONCAT14(-(((v12 as u64) >> 0x20) as u8 == v10),CONCAT13(-(((v12 as u64) >> 0x18) as u8 == v10),CONCAT12(-(((v12 as u64) >> 0x10) as u8 == v10),CONCAT11(-(((v12 as u64) >> 8) as u8 == v10),-(v12 as u8 == v10))))))));
    loop {
      v7 &= 0x8080808080808080;
      while v7 != 0 {
        v6 = (v7 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v7 >> 7 & 0xff00ff00ff00ff) << 8;
        v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
        v1 = v3 + (v11 + ((LZCOUNT(v6 >> 0x20 | v6 << 0x20) as u64) >> 3) & v5) * -0x28;
        if v4 == *((v1 + -0x20) as *mut u64) && v2 == *((v1 + -0x28) as *mut i64) {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1 + -0x18); // tail-call
          return;
        }
        v7 = v7 - 1 & v7;
      }
      if NEON_umaxv(CONCAT17(-(((v12 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v12 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v12 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v12 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v12 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v12 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v12 as u64) >> 8) as u8 == 0xff),-(v12 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v9 += 8;
      v11 = v11 + v9 & v5;
      v12 = *((v3 + v11) as *mut u64);
      v7 = CONCAT17(-(((v12 as u64) >> 0x38) as u8 == v10),CONCAT16(-(((v12 as u64) >> 0x30) as u8 == v10),CONCAT15(-(((v12 as u64) >> 0x28) as u8 == v10),CONCAT14(-(((v12 as u64) >> 0x20) as u8 == v10),CONCAT13(-(((v12 as u64) >> 0x18) as u8 == v10),CONCAT12(-(((v12 as u64) >> 0x10) as u8 == v10),CONCAT11(-(((v12 as u64) >> 8) as u8 == v10),-(v12 as u8 == v10))))))));
    }
  }
  __RNvMs7_NtCs3D23YHuNlAj_7deltadb7historyNtB5_9HistoryId5short(a0); // tail-call
  return;
}
