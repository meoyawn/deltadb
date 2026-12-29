// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_settings::encrypted_cache::SettingsCache>::new
// Address: 0x104abcfac; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache3new(mut a0: *mut [u8; 16], mut a1: u64, mut a2: u64, mut a3: *mut i16, mut a4: u64) // return-dupe x5
{
  let mut v1: u64; // x0
  let mut v2: *mut u64; // stack - 0x110 | x1 | x8
  let mut v3: *mut u64; // stack - 0x110 | stack - 0xb8 | x1 | x8
  let mut v4: *mut u64; // stack - 0x110 | stack - 0x168 | x1 | x8
  let mut v5: [u8; 16]; // q0 | stack - 0x88
  let mut v6: u64; // d0 | q1 | stack - 0x70 | stack - 0xf8
  let mut v7: u8; // stack - 0x51
  let mut v8: *mut i64; // x0 | x22
  let mut v9: *mut u64; // stack - 0x168 | x1
  let mut v10: *mut i16; // x9
  let mut v11: *mut i16; // x2 | x21 | x22 | x9
  let mut v12: u64; // x10 | x21 | x23 | x3
  let mut v13: [u8; 16]; // x1:x0
  let mut v14: u8; // stack - 0x108 | stack - 0x160 | w9
  let mut v15: [u8; 7]; // stack - 0x107 | stack - 0x15f
  let mut v16: u64; // stack - 0x158 | x1
  let mut v17: u8; // stack - 0x150 | stack - 0xf8
  let mut v18: u64; // q0 | stack - 0x137 | stack - 0xdf
  let mut v19: u64; // d0 | stack - 0x12f | stack - 0xd7
  let mut v20: [u8; 7]; // stack - 0x127 | stack - 0xcf
  let mut v21: u8; // stack - 0x120 | stack - 0xc8
  let mut v22: [u8; 7]; // stack - 0x11f | stack - 0xc7
  let mut v23: u64; // q0 | stack - 0x118 | stack - 0xc0
  let mut v24: u8; // stack - 0x108 | w9
  let mut v25: [u8; 7]; // stack - 0x107
  let mut v26: u8; // stack - 0x100
  let mut v27: [u8; 7]; // stack - 0xff
  let mut v28: u8; // stack - 0xf8
  let mut v29: [u8; 7]; // stack - 0xf7
  let mut v30: u8; // stack - 0xf0
  let mut v31: [u8; 7]; // stack - 0xef
  let mut v32: u8; // stack - 0xe8
  let mut v33: [u8; 7]; // stack - 0xe7
  let mut v34: u64; // q0 | stack - 0xdf
  let mut v35: u64; // d0 | stack - 0xd7
  let mut v36: [u8; 7]; // stack - 0xcf
  let mut v37: u8; // stack - 0xc8
  let mut v38: [u8; 7]; // stack - 0xc7
  let mut v39: u64; // q0 | stack - 0xc0
  let mut v40: u8; // stack - 0x108 | stack - 0xb0 | w9
  let mut v41: [u8; 7]; // stack - 0x107 | stack - 0xaf
  let mut v42: u8; // stack - 0x100 | stack - 0xa8
  let mut v43: [u8; 7]; // stack - 0xa7 | stack - 0xff
  let mut v44: u8; // stack - 0xa0 | stack - 0xf8
  let mut v45: u64; // stack - 0x98
  let mut v46: u8; // stack - 0x90 | stack - 0xe8
  let mut v47: [u8; 7]; // stack - 0x8f | stack - 0xe7
  let mut v48: u64; // d1 | stack - 0x100 | stack - 0x78 | x8
  let mut v49: u64; // d2 | q0 | stack - 0x68 | stack - 0xf0
  let mut v50: u64; // q2 | stack - 0x60 | stack - 0xe8 | x8
  
  if a4 != 2 { // branch-flip
    if a4 != 1 { // branch-flip
      if a4 == 0 {
// label_104abd1ac:
        *((*a0 as i64 + 8) as *mut u8) = 0;
        *(*a0 as *mut u64) = 0xffffffffffffffff;
        return;
      }
      if 0x10 <= a4 {
        if __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0,a3,a4) != 1 {
          /* kuna: unstructured goto to label_104abd074 */ panic!("kuna: unstructured goto to label_104abd074");
        }
        /* kuna: unstructured goto to label_104abd1ac */ panic!("kuna: unstructured goto to label_104abd1ac");
      }
    }
    else if *(a3 as *mut u8) == b'.' {
      /* kuna: unstructured goto to label_104abd1ac */ panic!("kuna: unstructured goto to label_104abd1ac");
    }
    v11 = a3;
    v12 = a4;
    loop {
      v10 = (v11 as i64 + 1) as *mut i16;
      if *(v11 as *mut u8) == b'\0' {
        /* kuna: unstructured goto to label_104abd1ac */ panic!("kuna: unstructured goto to label_104abd1ac");
      }
      v12 -= 1;
      v11 = v10;
      if !(v12 != 0) {
        break;
      }
    }
  }
  else if ((*a3 == 0x2e2e || (*(a3 as *mut u8) == b'\0')) || (*((a3 as i64 + 1) as *mut u8) == b'\0')) {
    /* kuna: unstructured goto to label_104abd1ac */ panic!("kuna: unstructured goto to label_104abd1ac");
  }
// label_104abd074:
  v45 = 0;
  v3 = core::ptr::null_mut__;
  v43 = 0;
  v42 = 0;
  __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&mut v2,&mut v3,_https___delta_dev_settings__,0x1b);
  if v2 == 0xffffffffffffffff as *mut u64 {
    *((*a0 as i64 + 8) as *mut u8) = 0;
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    return;
  }
  v18 = v34;
  v19 = v35;
  v20 = v36;
  v22 = v38;
  v21 = v37;
  v23 = v39;
  v17 = v28;
  v16 = CONCAT71(v27,v26);
  v15 = v25;
  v4 = v2;
  v14 = v24;
  __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url17path_segments_mut(&mut v2,&mut v4);
  if v2 != 0xffffffffffffffff as *mut u64 { // branch-flip
    v42 = v26;
    v41 = v25;
    v44 = v28;
    v43 = v27;
    v45 = CONCAT71(v31,v30);
    v47 = v33;
    v46 = v32;
    v3 = v2;
    v40 = v24;
    __RNvMs_NtCs3N5aYKVk5GD_3url13path_segmentsNtB4_15PathSegmentsMut4push(__RNvMs_NtCs3N5aYKVk5GD_3url13path_segmentsNtB4_15PathSegmentsMut12pop_if_empty(&mut v3),a3,a4);
    __RNvXNtCs3N5aYKVk5GD_3url13path_segmentsNtB2_15PathSegmentsMutNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
    if v3 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v41,v40),v3,1);
    }
    v13 = __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4path(&mut v4);
    v8 = SUB168(v13,0);
    if (10 <= SUB168(v13,8) && (*v8 == 0x676e69747465732f && *(&mut v8[1] as *mut i16) == 0x2f73)) {
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(&mut v2,a1,a2);
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v5,CONCAT71(v25,v24),CONCAT71(v27,v26),v8 as i64 + 10,SUB168(v13,8) - 10);
      if v2 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v25,v24),v2,1);
      }
      v1 = CONCAT71(v15,v14);
      v6 = 0;
      v49 = 1;
      v50 = 0;
      v43 = 0x600000;
      v42 = 0x20;
      v3 = &mut v6;
      v41 = 0x109879d;
      v40 = 0x78;
      if __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v1,v16,&mut v3) != 0 {
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyError_,0x37,&mut v7,0x109879cd0,0x109879da8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v29 = ((v6 as u64) >> 8) as [u8; 7];
      v28 = v6 as u8;
      v31 = ((v49 as u64) >> 8) as [u8; 7];
      v30 = v49 as u8;
      v33 = ((v50 as u64) >> 8) as [u8; 7];
      v32 = v50 as u8;
      v27 = ((v48 as u64) >> 8) as [u8; 7];
      v26 = v48 as u8;
      *a0 = v5._0_16_;
      *(a0[1] as *mut u64) = v48;
      *(&mut a0[1][8] as *mut u64) = v6;
      *(a0[2] as *mut u64) = v49;
      *(&mut a0[2][8] as *mut u64) = v50;
      v9 = v4;
      if v4 == core::ptr::null_mut__ {
        return;
      }
    }
    else {
      *((*a0 as i64 + 8) as *mut u8) = 0;
      *(*a0 as *mut u64) = 0xffffffffffffffff;
      v9 = v4;
      if v4 == core::ptr::null_mut__ {
        return;
      }
    }
  }
  else {
    *((*a0 as i64 + 8) as *mut u8) = 0;
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    v9 = v4;
    if v4 == core::ptr::null_mut__ {
      return;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v15,v14),v9,1);
  return;
}
