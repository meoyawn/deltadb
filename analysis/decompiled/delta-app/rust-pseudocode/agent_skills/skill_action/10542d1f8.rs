// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::skill_action
// Address: 0x10542d1f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills12skill_action(mut a0: *mut u64, mut a1: i64) // return-dupe
{
  let mut v1: u64; // stack - 0x178 | x8
  let mut v2: *mut i64; // stack - 0xb8 | x20 | x8
  let mut v3: [i64; 3]; // stack - 0x128 | stack - 0xd0 | x0 | x22
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x128 | stack - 0x130 | x22 | x26
  let mut v5: u64; // stack - 0x70
  let mut v6: bool; // tmpzr | w24 | zr
  let mut v7: i64; // x0
  let mut v8: u64; // stack - 0x130 | x26 | x8
  let mut v9: u64; // x25 | x9
  let mut v10: *mut u64; // stack - 0x170 | x20 | x24
  let mut v11: *mut i32; // stack - 0x168 | x21 | x22
  let mut v12: i64; // stack - 0x128 | stack - 0xd0 | x0 | x22
  let mut v13: [u8; 16]; // x1:x0
  let mut v14: *mut u64; // stack - 0x170 | x20 | x24
  let mut v15: *mut i32; // stack - 0x168 | stack - 0xe8 | x0 | x21 | x22
  let mut v16: i64; // stack - 0x160 | stack - 0xe0 | x1 | x23
  let mut v17: *mut u64; // d0 | d1 | stack - 0x120
  let mut v18: *mut *const (); // q0 | q1 | stack - 0x118
  let mut v19: [u8; 16]; // q1 | stack - 0x110
  let mut v20: [u8; 16]; // q0 | q2 | stack - 0x100
  let mut v21: u64; // stack - 0xf0 | x8
  let mut v22: *mut i32; // stack - 0x168 | stack - 0xe8 | x0 | x21 | x22
  let mut v23: i64; // stack - 0x160 | stack - 0xe0 | x1 | x23
  let mut v24: *mut *const (); // stack - 0xb0
  let mut v25: *mut u64; // d0 | stack - 0x120 | stack - 0xa8 | x8
  let mut v26: *mut *const (); // q0 | stack - 0x118 | stack - 0xa0
  let mut v27: [u8; 16]; // q1 | stack - 0x110 | stack - 0x98
  let mut v28: [u8; 16]; // q0 | stack - 0x100 | stack - 0x88
  let mut v29: u64; // stack - 0x78 | stack - 0xf0 | x8
  let mut v30: u64; // stack - 0x68
  
  v7 = __RNvXs0_NtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5indexeNtB5_5Index10index_into(0x1090fb985,0xc,a1 + 0x30);
  if v7 != 0 { // branch-flip
    __RNvXs3_NtCs1zTTHmHUWdm_13serde_yaml_ng5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v1,v7);
    v9 = v1 ^ 0x8000000000000000;
    if 0 <= (v1 as i64) {
      v9 = 5;
    }
    if v9 != 3 { // branch-flip
      if v9 != 6 {
        __RNvMsi_NtNtCs1zTTHmHUWdm_13serde_yaml_ng5value2deNtB7_5Value10unexpected(v3,&mut v1);
        v5 = 0x1098b9ba0;
        v30 = 0x1098b9bb0;
        v24 = __RNvXNtCslyhr8wrNgdB_10serde_core2deNtB2_10UnexpectedNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v25 = &mut v5;
        v26 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRDNtNtCslyhr8wrNgdB_10serde_core2de8ExpectedEL_NtB6_7Display3fmtCswNYa5su7Pa_12agent_skills;
        v2 = v3;
        v12 = __RINvXs7_NtCs1zTTHmHUWdm_13serde_yaml_ng5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customNtNtCs8Mbv00yxnRz_4core3fmt9ArgumentsECswNYa5su7Pa_12agent_skills(0x10940e85a,&mut v2);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(&mut v1);
        /* kuna: unstructured goto to label_10542d374 */ panic!("kuna: unstructured goto to label_10542d374");
      }
      v10 = *v14 as *mut u64;
      v11 = v14[1] as *mut i32;
      v13 = __RNvNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value6tagged6nobang(v11,v14[2]);
      v17 = v14[5] as *mut u64;
      v18 = v14[6] as *mut *const ();
      v19._0_16_ = *(&mut v14[7] as *mut [u8; 16]);
      v20._0_16_ = *(&mut v14[9] as *mut [u8; 16]);
      v21 = v14[0xb];
      v4._0_16_ = *(&mut v14[3] as *mut [u8; 16]);
      v22 = SUB168(v13,0);
      v23 = SUB168(v13,8);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,0x60,8);
      v15 = SUB168(v13,0);
      v16 = SUB168(v13,8);
    }
    else {
      v22 = v15;
      v23 = v16;
      v4._0_8_ = 0xffffffffffffffff;
      v10 = v14;
      v11 = v15;
    }
    v8 = v4._0_8_;
    if (v16 != 4 || (*v15 != 0x646e616c)) {
      v6 = 1;
      v12 = __RNvYNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error15unknown_variantCswNYa5su7Pa_12agent_skills(v15,v16,0x1098b9b90,1);
      if v8 as *mut i64 != 0xffffffffffffffff as *mut i64 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(v4);
        v6 = 1;
      }
    }
    else if v4._0_8_ as *mut i64 != 0xfffffffffffffffe as *mut i64 { // branch-flip
      v25 = v17;
      v26 = v18;
      v27._0_16_ = v19._0_16_;
      v28._0_16_ = v20._0_16_;
      v29 = v21;
      v2 = v4._0_8_ as *mut i64;
      v24 = v4._8_8_ as *mut *const ();
      v12 = __RNvXs2_NtNtCs1zTTHmHUWdm_13serde_yaml_ng5value2deNtB5_19VariantDeserializerNtNtCslyhr8wrNgdB_10serde_core2de13VariantAccess12unit_variant(&mut v2);
      v6 = v12 != 0;
    }
    else {
      v6 = 1;
      v12 = v4._8_8_;
    }
    if v10 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v10,1);
    }
    if (v9 != 3 && (v9 != 6)) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(&mut v1);
    }
    if v6 {
// label_10542d374:
      v2 = v3;
      v24 = __RNvXs4_NtCs1zTTHmHUWdm_13serde_yaml_ng5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v3[0] = v12;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v4[8],0x10940ec3e,&mut v2);
      v4._0_8_ = 2;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorECswNYa5su7Pa_12agent_skills(v3[0]);
      a0[1] = v4._0_8_;
      a0[2] = v4._8_8_;
      a0[3] = v17 as u64;
      a0[4] = v18 as u64;
      *a0 = 2;
      return;
    }
    v8 = 1;
  }
  else {
    v8 = 0;
  }
  *a0 = v8;
  a0[1] = v12;
  return;
}
