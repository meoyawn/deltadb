// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::tenant_config::parse_origin
// Address: 0x101c1f49c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config12parse_origin(mut a0: *mut i64, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64) // return-dupe
{
  let mut v1: [u8; 16]; // stack - 0xc8 | x1:x0
  let mut v2: *mut u8; // tmp
  let mut v3: *mut *const (); // stack - 0x90 | x21
  let mut v4: u64; // stack - 0x100 | x1
  let mut v5: *mut u8; // sp | stack - 0x98 | x20
  let mut v6: *mut u8; // d0 | stack - 0xf0
  let mut v7: *mut u8; // sp | stack - 0x40
  let mut v8: bool; // tmpzr | zr
  let mut v9: i64; // x0
  let mut v10: u64; // x3
  let mut v11: u64; // stack - 0xf8 | x2
  let mut v12: *mut i32; // q0 | stack - 0xe8
  let mut v13: u64; // d0 | d1 | stack - 0x88 | stack - 0xe0 | x1
  let mut v14: i64; // q0 | q1 | stack - 0x80 | stack - 0xd8
  let mut v15: [u8; 16]; // d0 | q0 | q1 | stack - 0x78 | stack - 0xd0 | w3
  let mut v16: [u8; 16]; // d1 | q1 | q2 | stack - 0x68 | stack - 0xc0
  let mut v17: [u8; 16]; // d0 | q0 | stack - 0x58 | stack - 0xb0
  let mut v18: i64; // stack - 0x48 | stack - 0xa0 | x8
  let mut v19: *mut *const (); // stack - 0x90 | x21
  let mut v20: u64; // d0 | stack - 0x88 | stack - 0xe0 | x1
  let mut v21: i64; // q0 | stack - 0x80
  let mut v22: [u8; 16]; // q1 | stack - 0x78 | stack - 0xd0
  let mut v23: [u8; 16]; // q2 | stack - 0x68
  let mut v24: [u8; 16]; // q0 | stack - 0x58
  let mut v25: i64; // stack - 0x48 | x8
  let mut v26: *mut *const (); // stack - 0x38
  
  v1._8_8_ = 0;
  v1._0_8_ = v15._8_8_;
  v15._0_16_ = v1._0_16_ << 0x40;
  v6 = core::ptr::null_mut__;
  v13 = 0;
  v4 = a1;
  v11 = a2;
  __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&mut v5,&mut v6,a3,a4);
  v2 = v5 as *mut u8;
  if v5 == 0xffffffffffffffff as *mut u64 {
    v26 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
    v7 = &mut v4;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v6,0x10938a559,&mut v7);
    v9 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCs3N5aYKVk5GD_3url6parser10ParseErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(v19 as u64 & 0xff,&mut v6);
    *a0 = -1;
    a0[1] = v9;
    return;
  }
  v3 = v19;
  v13 = v20;
  v14 = v21;
  v15._0_16_ = v22._0_16_;
  v16._0_16_ = v23._0_16_;
  v17._0_16_ = v24._0_16_;
  v18 = v25;
  v6 = v5 as *mut u8;
  v12 = v19 as *mut i32;
  v15._12_4_ = SUB164(v22._0_16_,0xc);
  v10 = (v15._12_4_ as u32) as u64;
  v8 = v15._12_4_ != 0; // branch-flip
  if v8 {
    if v20 <= v10 { // branch-flip
      if (v20 != v10 || (v19 == core::ptr::null_mut__)) {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v19,v20,0,v10,0x1095e6fa0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
    }
    else if *((v19 as i64 + v10) as *mut u8) <= 0xbf {
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v19,v20,0,v10,0x1095e6fa0);
    }
    v8 = v15._12_4_ == 5;
    if ((v8 && (*(v19 as *mut i32) == 0x70747468 && *((v19 as i64 + 4) as *mut u8) == b's')) && (__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8host_str(&mut v6) != 0)) {
      v1._0_16_ = __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4path(&mut v6);
      if (((SUB168(v1._0_16_,8) == 1 && (*SUB168(v1._0_16_,0) == b'/')) && ((__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url5query(&mut v6) == 0 && ((__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8fragment(&mut v6) == 0 && (SUB168(__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8username(&mut v6),8) == 0)))))) && (__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8password(&mut v6) == 0)) {
        a0[4] = v15._0_8_;
        a0[5] = v15._8_8_;
        a0[6] = v16._0_8_;
        a0[7] = v16._8_8_;
        a0[8] = v17._0_8_;
        a0[9] = v17._8_8_;
        a0[10] = v18;
        *a0 = v6 as i64;
        a0[1] = v12 as i64;
        a0[2] = v13;
        a0[3] = v14;
        return;
      }
    }
  }
  else if v19 == core::ptr::null_mut__ {
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v19,v20,0,v10,0x1095e6fa0);
  }
  v19 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
  v5 = &mut v4;
  v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109381c04,&mut v5);
  *a0 = -1;
  a0[1] = v9;
  if v2 == core::ptr::null_mut__ {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
  return;
}
