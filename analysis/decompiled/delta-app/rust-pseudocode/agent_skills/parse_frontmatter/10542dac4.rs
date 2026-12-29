// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::parse_frontmatter
// Address: 0x10542dac4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills17parse_frontmatter(mut a0: *mut [u8; 16], mut a1: u64, mut a2: u64) // return-dupe x4
{
  let mut v1: *mut u64; // x27
  let mut v2: u8; // w8
  let mut v3: [u8; 16]; // stack - 0x168 | x1:x0
  let mut v4: u64; // stack - 0x1d0 | stack - 0x1d8 | x8
  let mut v5: *mut u64; // stack - 0x1c8 | x26 | x28 | x8
  let mut v6: i64; // stack - 0x1d0 | stack - 0x1d8 | x8
  let mut v7: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x140 | x8
  let mut v8: *mut u64; // q0 | stack - 0x100 | stack - 0x1a8 | stack - 0x1b8 | x22 | x24
  let mut v9: i64; // d0 | stack - 0x108 | x8
  let mut v10: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x140 | stack - 0x180 | x21 | x8
  let mut v11: u64; // stack - 0x88
  let mut v12: [u8; 17]; // stack - 0x71
  let mut v13: *mut i16; // stack - 0x1b0 | x0 | x21
  let mut v14: *mut u64; // stack - 0x178 | x0 | x20
  let mut v15: *mut u64; // x1 | x20 | x26
  let mut v16: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x180 | x21
  let mut v17: i64; // stack - 0x1c0 | x22
  let mut v18: *mut u64; // q0 | stack - 0x100 | stack - 0x1a8 | stack - 0x1b8 | x1 | x20 | x22 | x24 | x26
  let mut v19: *mut u64; // x23 | x28
  let mut v20: *mut u64; // stack - 0x1c8 | x23 | x26 | x28 | x8
  let mut v21: u64; // d0 | ram 0x106fe7210 | ram 0x107e21ea0 | stack - 0x170 | x23
  let mut v22: *mut u64; // q0 | stack - 0x100 | x22 | x24
  let mut v23: *mut u64; // q0 | stack - 0x100 | stack - 0x1a8 | x22 | x24
  let mut v24: *mut u64; // stack - 0x1c8 | x23 | x26 | x28 | x8
  let mut v25: u64; // q0 | ram 0x106fe7218 | ram 0x107e21ea8
  let mut v26: *mut u64; // stack - 0x1c8 | x26 | x28 | x8
  let mut v27: i64; // stack - 0x1c0 | x22
  let mut v28: *mut i16; // stack - 0x1b0 | x0 | x21
  let mut v29: u64; // stack - 0x1a8 | x24
  let mut v30: *mut u64; // q0 | stack - 0x138 | stack - 0x178 | x20
  let mut v31: [u8; 16]; // q1 | stack - 0x128 | stack - 0x130 | stack - 0x170 | x23
  let mut v32: [u8; 16]; // q0 | stack - 0x120 | stack - 0x160
  let mut v33: u64; // stack - 0x110 | stack - 0x150 | x8
  let mut v34: *mut u64; // q0 | stack - 0x138
  let mut v35: u64; // stack - 0x130
  let mut v36: u64; // stack - 0x128
  let mut v37: [u8; 16]; // q0 | stack - 0x120
  let mut v38: u64; // stack - 0x110 | x8
  let mut v39: *mut u64; // q0 | stack - 0x100 | x22 | x24
  let mut v40: u64; // d1 | stack - 0xf8
  let mut v41: u64; // q1 | stack - 0xf0
  let mut v42: [u8; 16]; // q0 | stack - 0xe8
  let mut v43: [u8; 16]; // q1 | stack - 0xd8
  let mut v44: u64; // d0 | stack - 0xc8
  let mut v45: u64; // q0 | stack - 0xc0
  let mut v46: u64; // d1 | stack - 0xb8
  let mut v47: u64; // q1 | stack - 0xb0
  let mut v48: u64; // d0 | stack - 0xa8
  let mut v49: u64; // q0 | stack - 0xa0
  let mut v50: u64; // d1 | stack - 0x98
  let mut v51: u64; // q1 | stack - 0x90
  let mut v52: u64; // stack - 0x80
  
  v3._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre18trim_start_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECswNYa5su7Pa_12agent_skills(a1,a2);
  v15 = SUB168(v3._0_16_,8);
  v13 = SUB168(v3._0_16_,0);
  if ((0x3 as *mut u64) <= v15 && (*v13 == 0x2d2d && *(&mut v13[1] as *mut u8) == b'-')) {
    v17 = 0;
    v19 = core::ptr::null_mut__;
    v6 = 0;
    v26 = 0x8 as *mut u64;
    v27 = 0;
    loop {
      if *((v13 as i64 + v19 as i64) as *mut u8) == b'\n' && ((v19 as i64 + 4) as *mut u64) <= v15 {
        v18 = (v15 as i64 - 4) as *mut u64;
        if (0xfffffffffffffffc as *mut u64) <= v19 {
          /* kuna: unstructured goto to label_10542de58 */ panic!("kuna: unstructured goto to label_10542de58");
        }
        if *((v13 as i64 + v19 as i64 + 1) as *mut [u8; 3]) == 0x2d2d2d {
          v18 = v15;
          if (v15 as i64 - 4) as *mut u64 != v19 {
            v2 = *((v13 as i64 + v19 as i64 + 4) as *mut u8);
            v18 = (v19 as i64 + 5) as *mut u64;
            if v2 != b'\n' {
              if ((v15 <= v18 || (v2 != b'\r')) || (*((v13 as i64 + v19 as i64 + 5) as *mut u8) != b'\n')) {
                /* kuna: unstructured goto to label_10542db80 */ panic!("kuna: unstructured goto to label_10542db80");
              }
              v18 = (v19 as i64 + 6) as *mut u64;
            }
          }
          if v17 == v6 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime2io12scheduled_io11ScheduledIoEE8grow_oneB1b_(&mut v6);
          }
          v26[v17] = v18 as u64;
          v17 += 1;
          v27 = v17;
        }
      }
// label_10542db80:
      v5 = v26;
      v4 = v6;
      v19 = (v19 as i64 + 1) as *mut u64;
      if !(v15 != v19) {
        break;
      }
    }
    if v17 == 0 {
      *a0 = dat_107dbc6c0;
      if v6 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v6 << 3,8);
      return;
    }
    v1 = &mut v26[v17];
    v22 = core::ptr::null_mut__;
    v20 = v26;
// label_10542dc48:
    v24 = v20;
    loop {
      v19 = &mut v20[1];
      v23 = *v20 as *mut u64;
      if v23 != core::ptr::null_mut__ {
        if v15 <= v23 { // branch-flip
          if v15 != v23 {
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v13,v15,0,v23,0x1098b9de8); // return-dupe
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
        }
        else if *((v13 as i64 + v23 as i64) as *mut u8) <= 0xbf {
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v13,v15,0,v23,0x1098b9de8);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20);
        }
      }
      v8 = 0x8000000000000000 as *mut u64;
      v28 = v13;
      v29 = v23;
      __RNvXs_NtCs1zTTHmHUWdm_13serde_yaml_ng2deNtB4_12DeserializerNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v7,&mut v8);
      if v7 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
        break;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng2de12DeserializerECswNYa5su7Pa_12agent_skills(&mut v8);
      v20 = v19;
      v24 = v19;
      if v19 == v1 {
        if v4 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4 << 3,8);
        }
        v18 = v22;
        if v22 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10542dd64 */ panic!("kuna: unstructured goto to label_10542dd64");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,1) as *mut u64;
        if v14 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20);
        }
        *v14 = dat_1090fb965;
        v14[1] = dat_1090fb96d;
        v14[2] = dat_1090fb975;
        v14[3] = dat_1090fb97d;
        v16 = 0x20 as *mut *mut *mut *mut *mut *mut *mut u64;
        v21 = 0x20;
        /* kuna: unstructured goto to label_10542de0c */ panic!("kuna: unstructured goto to label_10542de0c");
      }
    }
    v31._8_8_ = v36;
    v31._0_8_ = v35;
    v10 = v7;
    v30 = v34;
    v32._0_16_ = v37._0_16_;
    v33 = v38;
    v11 = 0x1090fb8b0;
    v52 = 0x10;
    v7 = 0x1098b9e00 as *mut *mut *mut *mut *mut *mut *mut u64;
    v34 = 0x5 as *mut u64;
    __RINvMNtCs1zTTHmHUWdm_13serde_yaml_ng2deNtB3_12Deserializer2deNtCswNYa5su7Pa_12agent_skills16SkillFrontmatterNCINvXs0_B3_BB_NtNtCslyhr8wrNgdB_10serde_core2de12Deserializer18deserialize_structNtNvXNvBZ_s_1__BX_NtB1Z_11Deserialize11deserialize9___VisitorE0EBZ_(&mut v9,&mut v10,&mut v11,&mut v7);
    if v9 == -1 {
      /* kuna: unstructured goto to label_10542dd04 */ panic!("kuna: unstructured goto to label_10542dd04");
    }
    if v23 == core::ptr::null_mut__ {
// label_10542de7c:
      *(a0[4] as *mut u64) = v44;
      *(&mut a0[4][8] as *mut u64) = v45;
      *(a0[5] as *mut u64) = v46;
      *(&mut a0[5][8] as *mut u64) = v47;
      *(a0[6] as *mut u64) = v48;
      *(&mut a0[6][8] as *mut u64) = v49;
      *(a0[7] as *mut u64) = v50;
      *(&mut a0[7][8] as *mut u64) = v51;
      *(*a0 as *mut i64) = v9;
      *(&mut (*a0)[8] as *mut *mut u64) = v39;
      *(a0[1] as *mut u64) = v40;
      *(&mut a0[1][8] as *mut u64) = v41;
      a0[2] = v42._0_16_;
      a0[3] = v43._0_16_;
      *(a0[8] as *mut i64) = v13 as i64 + v23 as i64;
      *(&mut a0[8][8] as *mut i64) = v15 as i64 - v23 as i64;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng2de12DeserializerECswNYa5su7Pa_12agent_skills(&mut v8);
      if v4 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4 << 3,8);
      }
      if v22 == core::ptr::null_mut__ {
        return;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorECswNYa5su7Pa_12agent_skills(v22);
      return;
    }
    if v15 <= v23 { // branch-flip
      if v15 == v23 {
        /* kuna: unstructured goto to label_10542de7c */ panic!("kuna: unstructured goto to label_10542de7c");
      }
    }
    else if 0xc0 <= *((v13 as i64 + v23 as i64) as *mut u8) {
      /* kuna: unstructured goto to label_10542de7c */ panic!("kuna: unstructured goto to label_10542de7c");
    }
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v13,v15,v23,v15,0x1098b9e50);
    v18 = v23;
// label_10542de58:
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v19 as i64 + 1,v19 as i64 + 4,v15,0x1098b9e68);
    /* kuna: unstructured goto to label_10542de70 */ panic!("kuna: unstructured goto to label_10542de70");
  }
  v21 = dat_106fe7210;
  v25 = dat_106fe7218;
// label_10542db24:
  *(*a0 as *mut u64) = v21;
  *(&mut (*a0)[8] as *mut u64) = v25;
  return;
// label_10542dd04:
  v18 = v39;
  if v22 != core::ptr::null_mut__ {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorECswNYa5su7Pa_12agent_skills(v22);
  }
  v20 = &mut v24[1];
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng2de12DeserializerECswNYa5su7Pa_12agent_skills(&mut v8);
  v22 = v18;
  if v20 == v1 {
    /* kuna: unstructured goto to label_10542dd28 */ panic!("kuna: unstructured goto to label_10542dd28");
  }
  /* kuna: unstructured goto to label_10542dc48 */ panic!("kuna: unstructured goto to label_10542dc48");
// label_10542dd28:
  if v4 != 0 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4 << 3,8);
    v23 = v18;
  }
  else {
// label_10542de70:
    v23 = v18;
  }
// label_10542dd64:
  v10 = core::ptr::null_mut__;
  v30 = 0x1 as *mut u64;
  v3._8_8_ = 0;
  v3._0_8_ = v31._8_8_;
  v31._0_16_ = v3._0_16_ << 0x40;
  v35 = 0x60000020;
  v7 = &mut v10 as *mut *mut *mut *mut *mut *mut *mut u64;
  v34 = 0x1098b9fb0 as *mut u64;
  v8 = v18;
  if __RNvXs4_NtCs1zTTHmHUWdm_13serde_yaml_ng5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v8,&mut v7) != 0 {
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10910b9c7,0x37,v12,0x1098b9f00,0x1098b9fe0);
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v13,v15,0,v23,0x1098b9de8);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20);
  }
  v14 = v30;
  v16 = v10;
  v21 = v31._0_8_;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorECswNYa5su7Pa_12agent_skills(v18);
// label_10542de0c:
  *(a0[1] as *mut *mut *mut *mut *mut *mut *mut *mut u64) = v16;
  *(&mut a0[1][8] as *mut *mut u64) = v14;
  *(a0[2] as *mut u64) = v21;
  v21 = dat_107e21ea0;
  v25 = dat_107e21ea8;
  /* kuna: unstructured goto to label_10542db24 */ panic!("kuna: unstructured goto to label_10542db24");
}
