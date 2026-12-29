// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::image_key_for_display_source
// Address: 0x1051fbf68; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsd3o7nXBhynO_6thread28image_key_for_display_source(mut a0: *mut struct_3, mut a1: u64) -> [u8; 16]
{
  let mut v1: [u8; 16]; // x1 | x19
  let mut v2: *mut u64; // x0 | x21 | x22
  let mut v3: *mut u8; // stack - 0x78 | x9
  let mut v4: i64; // stack - 0x68 | x1
  let mut v5: u64; // stack - 0x50
  let mut v6: *mut u64; // x0 | x22
  let mut v7: u64; // x0
  let mut v8: i64; // x1 | x21
  let mut v9: u64; // x1 | x19
  let mut v10: [u8; 16]; // x1:x0
  let mut v11: i64; // stack - 0x70 | x8
  let mut v12: *mut (); // stack - 0x60 | x20
  let mut v13: u64; // stack - 0x58 | x1 | x19
  let mut v14: *mut *const (); // stack - 0x48
  let mut v15: *mut *mut u8; // stack - 0x40 | x8
  let mut v16: *mut *const (); // stack - 0x38
  
  v11 = a1 - 0x13;
  if (a1 <= 0x12 || (((*a0).field_0x0 != 0x6d692d61746c6564 || (*a0).field_0x8 != 0x656372756f732d67) || *((&mut (*a0).field_0x8 as i64 + 3) as *mut i64) != 0x2f2f3a656372756f)) {
    v1._8_8_ = 0;
    v1._0_8_ = v9;
    return v1._0_16_ << 0x40;
  }
  v3 = (&mut a0[1].field_0x0 as i64 + 3) as *mut u8;
  v5 = 0x1098ad210;
  v14 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsd3o7nXBhynO_6thread;
  v15 = &mut v3;
  v16 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsd3o7nXBhynO_6thread;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v4,0x109406136,&mut v5);
  v10 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v13);
  v8 = SUB168(v10,8);
  v6 = SUB168(v10,0);
  v2 = v6;
  if v8 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,v6) as *mut u64;
  }
  if v2 != core::ptr::null_mut__ {
    *v2 = 1;
    v2[1] = 1;
    memcpy(&mut v2[2],v12,v13);
    if v4 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4,1);
    }
    v7 = v2 as u64;
    return v7;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v6,v8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
