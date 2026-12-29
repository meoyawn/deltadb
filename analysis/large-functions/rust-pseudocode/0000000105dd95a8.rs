// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105dd95a8
// Symbol: __RNvMsi_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_22InvalidFragmentLineage19diagnostic_metadata
// Demangled: <deltadb::worktree_text::InvalidFragmentLineage>::diagnostic_metadata

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsi_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_22InvalidFragmentLineage19diagnostic_metadata(mut a0: *mut *mut *const (), mut a1: *mut *const ())
{
  let mut v1: u8; // stack - 0x1f0 | w8
  let mut v2: u64; // x10 | x8 | x9
  let mut v3: *mut u64; // x23 | x9
  let mut v4: [u8; 16]; // d0 | q0 | q1 | stack - 0x120 | stack - 0x1d0 | stack - 0x1ef | stack - 0x1f0 | stack - 0x1f8 | stack - 0x210 | x8
  let mut v5: [u8; 16]; // q0 | q1 | stack - 0x138 | stack - 0x178 | stack - 0x180 | stack - 0x1d0 | stack - 0x1ef | stack - 0x1f0 | stack - 0x1f8 | x10 | x8 | x9
  let mut v6: [u8; 16]; // q0 | stack - 0x1e0 | x1:x0
  let mut v7: [u8; 16]; // q0 | ram 0x10774e700 | stack - 0x108 | stack - 0x270
  let mut v8: [u8; 16]; // q0 | q1 | ram 0x10993a820 | stack - 0x108 | stack - 0x170 | stack - 0x1b8 | stack - 0x280 | x1:x0
  let mut v9: [u8; 16]; // q0 | q1 | ram 0x10993a830 | stack - 0x108 | stack - 0x1a8 | stack - 0x290
  let mut v10: u64; // tmp
  let mut v11: [u8; 16]; // d0 | q0 | q1 | ram 0x10774e700 | stack - 0x108 | stack - 0x110 | stack - 0x118 | stack - 0x120 | stack - 0x1d0 | stack - 0x270 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x20 | x21 | x22 | x23 | x8 | x9
  let mut v12: *mut *const (); // d0 | stack - 0x110 | stack - 0x120 | stack - 0xc8 | stack - 0xd0 | x8
  let mut v13: *mut *const (); // q1 | stack - 0x220 | x0
  let mut v14: *mut *const (); // d1 | stack - 0x258
  let mut v15: i64; // stack - 0x1f8 | x9
  let mut v16: u8; // stack - 0x1f0 | w8
  let mut v17: i64; // stack - 0x198 | stack - 0x90 | x0
  let mut v18: u64; // stack - 0x138
  let mut v19: u64; // stack - 0x210
  let mut v20: [u8; 17]; // stack - 0x71
  let mut v21: *mut i64; // x0 | x20 | x25
  let mut v22: *mut u64; // stack - 0x130 | stack - 0x1c8 | stack - 0x1f0 | x0 | x23
  let mut v23: *mut (); // stack - 0x110 | x0 | x24 | x25
  let mut v24: u64; // stack - 0x120 | x0 | x22 | x24 | x9
  let mut v25: *mut u32; // stack - 0x1c8 | stack - 0x208 | x0
  let mut v26: *mut u8; // stack - 0x1c8 | stack - 0x1f0 | x0
  let mut v27: *mut *const (); // x0 | x23
  let mut v28: *mut [u8; 16]; // stack - 0x1c8 | stack - 0x1f0 | x0 | x20 | x21
  let mut v29: i64; // stack - 0x110 | x21 | x23 | x8
  let mut v30: *mut *const (); // d0 | stack - 0x110 | stack - 0x118 | stack - 0x120 | stack - 0x1c0 | stack - 0xd0 | x0 | x19 | x22 | x23 | x24 | x8
  let mut v31: u64; // stack - 0x178 | x8 | x9
  let mut v32: bool; // w19
  let mut v33: *mut [u8; 16]; // stack - 0x1c8 | x0 | x20 | x21
  let mut v34: *mut *const (); // stack - 0x108 | stack - 0x110 | stack - 0x118 | stack - 0x120 | stack - 0x1c0 | stack - 0x1d0 | stack - 0xc0 | x19 | x22 | x24
  let mut v35: *mut *const (); // stack - 0x110 | stack - 0x1c0 | x0 | x19 | x22 | x23 | x24
  let mut v36: *mut i64; // x25
  let mut v37: u64; // x26
  let mut v38: *mut *mut *const (); // stack - 0x298 | x27 | x8 | x9
  let mut v39: u64; // d0 | stack - 0x270
  let mut v40: u64; // q0 | stack - 0x268
  let mut v41: *mut *const (); // q1 | stack - 0x250
  let mut v42: *mut *const (); // d0 | stack - 0x248
  let mut v43: [u8; 16]; // d0 | q0 | q1 | ram 0x10993a820 | stack - 0x1b8 | stack - 0x240 | stack - 0x280
  let mut v44: [u8; 16]; // d1 | q0 | q1 | ram 0x10993a830 | stack - 0x1a8 | stack - 0x230 | stack - 0x290
  let mut v45: *mut *const (); // stack - 0x218 | x1 | x8
  let mut v46: *mut u32; // stack - 0x208 | x0
  let mut v47: u64; // stack - 0x200 | x8
  let mut v48: [u8; 7]; // stack - 0x1ef
  let mut v49: u8; // stack - 0x1e8
  let mut v50: [u8; 7]; // stack - 0x1e7
  let mut v51: u8; // stack - 0x1e0
  let mut v52: [u8; 7]; // stack - 0x1df
  let mut v53: u32; // stack - 0x1d8
  let mut v54: u32; // stack - 0x1d4
  let mut v55: *mut *const (); // d1 | stack - 0x110 | stack - 0x170 | stack - 0x1c0 | stack - 0xb8 | x19 | x22 | x24 | x8
  let mut v56: i64; // q1 | stack - 0x108 | stack - 0x1b8 | stack - 0xb0
  let mut v57: i64; // d1 | stack - 0x1b0 | stack - 0xa8
  let mut v58: i64; // q1 | stack - 0x1a8 | stack - 0xa0
  let mut v59: u64; // stack - 0x1a0 | stack - 0x98
  let mut v60: i64; // stack - 0x190 | stack - 0x88 | stack - 0xe0 | x1 | x8
  let mut v61: [u8; 16]; // q0 | stack - 0x128 | stack - 0x170 | stack - 0x1e7 | stack - 0x1e8 | stack - 0xb0 | x8
  let mut v62: i64; // d0 | d1 | stack - 0x160 | stack - 0xa8 | stack - 0xb0
  let mut v63: i64; // q0 | q1 | stack - 0x158 | stack - 0xa0 | stack - 0xa8
  let mut v64: i64; // stack - 0x140 | stack - 0x88 | stack - 0x90 | x8
  let mut v65: *mut u64; // stack - 0x130 | x0
  let mut v66: u64; // stack - 0x128 | stack - 0x170 | x8
  let mut v67: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x118 | stack - 0x1b8 | stack - 0x1c0 | stack - 0xc0 | stack - 0xd0 | x0 | x22 | x23 | x24 | x25
  let mut v68: [u8; 16]; // d0 | q0 | q1 | stack - 0x100 | stack - 0x1a8 | stack - 0x1b0 | stack - 0xa8 | stack - 0xb0 | stack - 0xf8
  let mut v69: [u8; 16]; // d1 | q0 | q1 | stack - 0x198 | stack - 0x1a0 | stack - 0x98 | stack - 0xa0 | stack - 0xa8 | stack - 0xb0 | stack - 0xe8 | stack - 0xf0
  let mut v70: i64; // stack - 0x190 | stack - 0x90 | stack - 0xa0 | stack - 0xe0 | x8
  let mut v71: *mut *const (); // q0 | stack - 0x108 | stack - 0x120 | stack - 0x180 | stack - 0xc8 | x8
  let mut v72: *mut *const (); // d0 | stack - 0x110 | stack - 0x118 | stack - 0xc0 | x0 | x21 | x22 | x8
  let mut v73: *mut *const (); // q0 | stack - 0xb8
  let mut v74: i64; // d0 | stack - 0x100 | stack - 0xb0
  let mut v75: i64; // d1 | q0 | stack - 0xa8 | stack - 0xf8
  let mut v76: i64; // d0 | d1 | q1 | stack - 0x150 | stack - 0xa0 | stack - 0xf0 | x8
  let mut v77: u64; // q0 | q1 | stack - 0x148 | stack - 0x98 | stack - 0xe8
  let mut v78: i64; // stack - 0x90 | x8
  let mut v79: i64; // stack - 0x88 | x8
  
  v21 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v21[2] as *mut u8) != 0x1 {
    /* kuna: unstructured goto to label_105dda718 */ panic!("kuna: unstructured goto to label_105dda718");
  }
  v13 = *v21 as *mut *const ();
  v45 = v21[1] as *mut *const ();
  v38 = a0;
  loop {
    *v21 = &mut v13[1] as i64;
    v9._0_16_ = dat_10993a830;
    v8._0_16_ = dat_10993a820;
    v14 = core::ptr::null_mut__;
    v41 = 0x8 as *mut *const ();
    v42 = core::ptr::null_mut__;
    v43._0_16_ = dat_10993a820;
    v44._0_16_ = dat_10993a830;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut u64;
    if v22 == core::ptr::null_mut__ {
      break;
    }
    *v22 = 0x64695f61746c6564;
    v4._8_8_ = v22 as u64;
    v4._0_8_ = 8;
    v55 = 0x8 as *mut *const ();
    v11._0_16_ = ZEXT816(1) << 0x40;
    v7._8_8_ = 0;
    v7._0_8_ = v67._8_8_;
    v67._0_16_ = v7._0_16_ << 0x40;
    a0 = v38;
    v72 = a1;
    if a1[8] != 1 { // branch-flip
// label_105dd96d4:
      v5._0_8_ = &mut a1[8] as u64;
      v12 = v5 as *mut *const ();
      v71 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdNtB6_7Display3fmtBA_;
      v73 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v11,0x10993bf38,0x10943cf7f,&mut v12) == 0 {
// label_105dd9714:
        v24 = v67._0_8_ as u64;
        if 0 <= (v67._0_8_ as i64) {
          /* kuna: unstructured goto to label_105dd972c */ panic!("kuna: unstructured goto to label_105dd972c");
        }
        v37 = 0;
        loop {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v37,v24);
// label_105dd972c:
          v34 = v11._0_8_;
          v10 = v11._8_8_ as u64;
          if v24 == 0 {
            v23 = 0x1 as *mut ();
            /* kuna: unstructured goto to label_105dd9768 */ panic!("kuna: unstructured goto to label_105dd9768");
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v37 = 1;
          v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v24,1) as *mut ();
          if !(v23 == core::ptr::null_mut__) {
            break;
          }
        }
        memcpy(v23,v10 as *mut (),v24);
// label_105dd9768:
        v11._8_8_ = v24 as *mut *const ();
        v11._0_8_ = 0x8000000000000003 as *mut *const ();
        v67._8_8_ = v24;
        v67._0_8_ = v23;
        v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v13,v4);
        v5._0_16_ = v4._0_16_;
        v61._0_8_ = v55 as u64;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,&mut v14,v24,v5,v11);
        v61._8_8_ = v74;
        v61._0_8_ = v73 as u64;
        v62 = v75;
        v63 = v76;
        v64 = v79;
        v5._8_8_ = v72 as u64;
        v5._0_8_ = v71 as u64;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v5);
        if v34 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v34,1);
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
        if v25 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105dda784 */ panic!("kuna: unstructured goto to label_105dda784");
        }
        *((v25 as i64 + 3) as *mut u32) = 0x6572756c;
        *v25 = 0x6c696166;
        v4._8_8_ = v25 as u64;
        v4._0_8_ = 7;
        v55 = 0x7 as *mut *const ();
        v34 = *(((a1[0x28] as u8) as u64 * 8 + 0x1091ddd68) as *mut *mut *const ());
        v35 = *(((a1[0x28] as u8) as u64 * 8 + 0x10993c080) as *mut *mut *const ());
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v34,1) as *mut ();
        if v23 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105dda790 */ panic!("kuna: unstructured goto to label_105dda790");
        }
        memcpy(v23,v35,v34 as u64);
        v11._8_8_ = v34;
        v11._0_8_ = 0x8000000000000003 as *mut *const ();
        v67._8_8_ = v34 as u64;
        v67._0_8_ = v23;
        v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v13,v4);
        v5._0_16_ = v4._0_16_;
        v61._0_8_ = v55 as u64;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,&mut v14,v24,v5,v11);
        v61._8_8_ = v74;
        v61._0_8_ = v73 as u64;
        v62 = v75;
        v63 = v76;
        v64 = v79;
        v5._8_8_ = v72 as u64;
        v5._0_8_ = v71 as u64;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v5);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut u8;
        v7._0_16_ = dat_10774e700;
        if v26 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105dda76c */ panic!("kuna: unstructured goto to label_105dda76c");
        }
        v26[8] = b'n';
        v26[9] = b't';
        *(v26 as *mut u64) = s_1091dd5d4._1123_8_;
        v4._8_8_ = v26 as u64;
        v4._0_8_ = 10;
        v55 = 0xa as *mut *const ();
        v36 = *(&mut a1[0x20] as *mut *mut i64);
        v11._0_16_ = dat_10774e700;
        v67._0_8_ = v36[0x1f] as *mut *const ();
        v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v13,v4);
        v5._0_16_ = v4._0_16_;
        v61._0_8_ = v55 as u64;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,&mut v14,v24,v5,v11);
        v61._8_8_ = v74;
        v61._0_8_ = v73 as u64;
        v62 = v75;
        v63 = v76;
        v64 = v79;
        v5._8_8_ = v72 as u64;
        v5._0_8_ = v71 as u64;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v5);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut u8;
        if v26 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105dda76c */ panic!("kuna: unstructured goto to label_105dda76c");
        }
        v26[8] = b'e';
        v26[9] = b'x';
        *(v26 as *mut u64) = s_1091dd5d4._1133_8_;
        v4._8_8_ = v26 as u64;
        v4._0_8_ = 10;
        v55 = 0xa as *mut *const ();
        v29 = *v36;
        if v29 != 1 { // branch-flip
          v11._0_8_ = 0x8000000000000000 as *mut *const ();
        }
        else {
          v29 = v36[1];
          v11._0_8_ = 0x8000000000000002 as *mut *const ();
        }
        v11._8_8_ = core::ptr::null_mut__;
        v67._0_8_ = v29 as *mut *const ();
        v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v13,v4);
        v5._0_16_ = v4._0_16_;
        v61._0_8_ = v55 as u64;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,&mut v14,v24,v5,v11);
        v61._8_8_ = v74;
        v61._0_8_ = v73 as u64;
        v62 = v75;
        v63 = v76;
        v64 = v79;
        v5._8_8_ = v72 as u64;
        v5._0_8_ = v71 as u64;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v5);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut u8;
        if v26 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105dda76c */ panic!("kuna: unstructured goto to label_105dda76c");
        }
        v26[8] = b'g';
        v26[9] = b'e';
        *(v26 as *mut u64) = s_1091dd5d4._1143_8_;
        v4._8_8_ = v26 as u64;
        v4._0_8_ = 10;
        v55 = 0xa as *mut *const ();
        v30 = v36[2] as *mut *const ();
        if v30 != 0x1 as *mut *const () { // branch-flip
          v24 = 0x8000000000000000;
        }
        else {
          v29 = v36[3];
          a1 = v36[4] as *mut *const ();
          __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB4_10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer15serialize_tuple(&mut v12,2);
          if v12 == 0xffffffffffffffff as *mut *const () {
            /* kuna: unstructured goto to label_105dda7cc */ panic!("kuna: unstructured goto to label_105dda7cc");
          }
          v34 = v72;
          v11._0_8_ = v12;
          v11._8_8_ = v71;
          v67._0_8_ = v72;
          if v72 == v12 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsiplOEWqr4uH_10serde_json5value5ValueE8grow_oneBQ_(v11);
          }
          *(&mut (v11._8_8_ as u64)[v34 as i64 * 0x48] as *mut [u8; 16]) = v7._0_16_;
          *((&mut (v11._8_8_ as u64)[v34 as i64 * 0x48] as *mut [u8; 16])[1] as *mut i64) = v29;
          v35 = &mut v34[1];
          if v35 == v11._0_8_ {
            v67._0_8_ = v35;
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsiplOEWqr4uH_10serde_json5value5ValueE8grow_oneBQ_(v11);
          }
          v11._8_8_ = &mut (v11._8_8_ as u64)[v35 as i64 * 0x48] as *mut *const ();
          v39 = SUB168(v7._0_16_,0);
          v40 = SUB168(v7._0_16_,8);
          *(v11._8_8_ as *mut u64) = v39;
          *(&mut v11._8_8_[8] as *mut u64) = v40;
          *(&mut v11._8_8_[0x10] as *mut *mut *const ()) = a1;
          v12 = *(((v11 as u64 | 8) as *mut i64) as *mut *mut *const ());
          v71 = ((v11 as u64 | 8) as *mut i64)[1] as *mut *const ();
          v24 = 0x8000000000000004;
          v30 = v11._0_8_;
        }
        v11._8_8_ = v30;
        v11._0_8_ = v24 as *mut *const ();
        v68._8_8_ = v73 as u64;
        v68._0_8_ = v72 as u64;
        v67._8_8_ = v71 as u64;
        v67._0_8_ = v12;
        v69._8_8_ = v75;
        v69._0_8_ = v74;
        v70 = v76;
        v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v13,v4);
        v5._0_16_ = v4._0_16_;
        v61._0_8_ = v55 as u64;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,&mut v14,v24,v5,v11);
        v61._8_8_ = v74;
        v61._0_8_ = v73 as u64;
        v62 = v75;
        v63 = v76;
        v64 = v79;
        v5._8_8_ = v72 as u64;
        v5._0_8_ = v71 as u64;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v5);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf,1) as *mut u64;
        if v22 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105dda79c */ panic!("kuna: unstructured goto to label_105dda79c");
        }
        *v22 = CONCAT17(s_1091dd5d4[0x488],s_1091dd5d4._1153_7_);
        *((v22 as i64 + 7) as *mut u64) = CONCAT71(s_1091dd5d4._1161_7_,s_1091dd5d4[0x488]);
        v15 = 0xf;
        v48 = ((v22 as u64) >> 8) as [u8; 7];
        v16 = v22 as u8;
        v50 = 0;
        v49 = 0xf;
        if *(&mut v36[0x18] as *mut u8) != 0x2 { // branch-flip
          __RNCNvMsi_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB7_22InvalidFragmentLineage19diagnostic_metadata0B9_(v11,&mut v36[0x13]);
          if v11._0_8_ == 0xffffffffffffffff as *mut *const () {
            /* kuna: unstructured goto to label_105dd9c38 */ panic!("kuna: unstructured goto to label_105dd9c38");
          }
          __RINvXNtNtCsiplOEWqr4uH_10serde_json5value3serNtB5_5ValueNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeNtB3_10SerializerECs3D23YHuNlAj_7deltadb(&mut v12,v11);
          if v12 == 0xffffffffffffffff as *mut *const () {
            /* kuna: unstructured goto to label_105dda5f8 */ panic!("kuna: unstructured goto to label_105dda5f8");
          }
        }
        else {
          v11._0_8_ = 0xffffffffffffffff as *mut *const ();
// label_105dd9c38:
          v12 = 0x8000000000000000 as *mut *const ();
        }
        v62 = v74;
        v63 = v75;
        v64 = v78;
        v5._8_8_ = v71 as u64;
        v5._0_8_ = v12 as u64;
        v61._8_8_ = v73 as u64;
        v61._0_8_ = v72 as u64;
        v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v13,&mut v15);
        v4[8] = v16;
        v4._0_8_ = v15;
        v4._9_7_ = v48;
        v55 = CONCAT71(v50,v49) as u64;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,&mut v14,v24,v4,v5);
        v57 = v75;
        v58 = v76;
        v17 = v78;
        v59 = v77;
        v60 = v79;
        v4._8_8_ = v72 as u64;
        v4._0_8_ = v71 as u64;
        v56 = v74;
        v55 = v73;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v4);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v11);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11,1) as *mut u8;
        if v26 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105dda7a8 */ panic!("kuna: unstructured goto to label_105dda7a8");
        }
        v26[0x10] = b'n';
        *(v26 as *mut [u8; 16]) = s_1091dd5d4._1168_16_;
        v15 = 0x11;
        v48 = ((v26 as u64) >> 8) as [u8; 7];
        v16 = v26 as u8;
        v50 = 0;
        v49 = 0x11;
        if *(&mut v36[0x1e] as *mut u8) != 0x2 { // branch-flip
          __RNCNvMsi_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB7_22InvalidFragmentLineage19diagnostic_metadata0B9_(v11,&mut v36[0x19]);
          if v11._0_8_ == 0xffffffffffffffff as *mut *const () {
            /* kuna: unstructured goto to label_105dd9d40 */ panic!("kuna: unstructured goto to label_105dd9d40");
          }
          __RINvXNtNtCsiplOEWqr4uH_10serde_json5value3serNtB5_5ValueNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeNtB3_10SerializerECs3D23YHuNlAj_7deltadb(&mut v12,v11);
          if v12 == 0xffffffffffffffff as *mut *const () {
            /* kuna: unstructured goto to label_105dda5f8 */ panic!("kuna: unstructured goto to label_105dda5f8");
          }
        }
        else {
          v11._0_8_ = 0xffffffffffffffff as *mut *const ();
// label_105dd9d40:
          v12 = 0x8000000000000000 as *mut *const ();
        }
        v62 = v74;
        v63 = v75;
        v64 = v78;
        v5._8_8_ = v71 as u64;
        v5._0_8_ = v12 as u64;
        v61._8_8_ = v73 as u64;
        v61._0_8_ = v72 as u64;
        v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v13,&mut v15);
        v4[8] = v16;
        v4._0_8_ = v15;
        v4._9_7_ = v48;
        v55 = CONCAT71(v50,v49) as u64;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,&mut v14,v24,v4,v5);
        v57 = v75;
        v58 = v76;
        v17 = v78;
        v59 = v77;
        v60 = v79;
        v4._8_8_ = v72 as u64;
        v4._0_8_ = v71 as u64;
        v56 = v74;
        v55 = v73;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v4);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v11);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u32;
        if v25 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105dda7b4 */ panic!("kuna: unstructured goto to label_105dda7b4");
        }
        *(&mut v25[1] as *mut u8) = 0x65;
        *v25 = 0x646f6e69;
        v19 = 5;
        v46 = v25;
        v47 = 5;
        v1 = *(&mut v36[0xf] as *mut u8);
        a0 = &mut v12;
        if v1 != 0x2 { // branch-flip
          v15 = v36[0xe];
          v49 = ((*((v36 as i64 + 0x79) as *mut u64) as u64) >> 0x38) as u8;
          v48 = *((v36 as i64 + 0x79) as *mut u64) as [u8; 7];
          v50 = *((v36 as i64 + 0x81) as *mut u64) as [u8; 7];
          v6._0_16_ = *(&mut v36[0x11] as *mut [u8; 16]);
          v54 = SUB164(v6._0_16_,0xc);
          v53 = SUB164(v6._0_16_,8);
          v52 = SUB167(v6._0_16_,1);
          v51 = SUB161(v6._0_16_,0);
          v16 = v1;
          if *(&mut v21[2] as *mut u8) != 0x1 { // branch-flip
            v6._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
            v60 = SUB168(v6._0_16_,8);
            v17 = SUB168(v6._0_16_,0);
            v21[1] = v60;
            *(&mut v21[2] as *mut u8) = 1;
          }
          else {
            v17 = *v21;
            v60 = v21[1];
          }
          *v21 = v17 + 1;
          v4._0_16_ = ZEXT816(8) << 0x40;
          v57 = SUB168(v8._0_16_,8);
          v56 = SUB168(v8._0_16_,0);
          v59 = SUB168(v9._0_16_,8);
          v58 = SUB168(v9._0_16_,0);
          v55 = core::ptr::null_mut__;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut u64;
          if v22 == core::ptr::null_mut__ {
            break;
          }
          *v22 = 0x64695f61746c6564;
          v18 = 8;
          v65 = v22;
          v66 = 8;
          v11._0_16_ = ZEXT816(1) << 0x40;
          v8._8_8_ = 0;
          v8._0_8_ = v67._8_8_;
          v67._0_16_ = v8._0_16_ << 0x40;
          if v16 != 0x1 { // branch-flip
// label_105dd9f08:
            v5._0_8_ = &mut v16 as u64;
            v12 = v5 as *mut *const ();
            v71 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdNtB6_7Display3fmtBA_;
            v72 = &mut v15 as *mut *const ();
            v73 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
            if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v11,0x10993bf38,0x10943cf7f,&mut v12) != 0 {
              /* kuna: unstructured goto to label_105dda6f4 */ panic!("kuna: unstructured goto to label_105dda6f4");
            }
          }
          else {
            v2 = (CONCAT17(v49,v48) & 0xff00ff00ff00ff00) >> 8 | (v48 as u64 & 0xff00ff00ff00ff) << 8;
            v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
            v31 = v2 >> 0x20 | v2 << 0x20;
            v2 = (CONCAT17(v51,v50) & 0xff00ff00ff00ff00) >> 8 | (v50 as u64 & 0xff00ff00ff00ff) << 8;
            v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
            v5._0_8_ = v2 >> 0x20 | v2 << 0x20;
            if !CARRY8(!(v31 + (v5._0_8_ > 999)),(v5._0_8_ <= 999) as u64) {
              /* kuna: unstructured goto to label_105dd9f08 */ panic!("kuna: unstructured goto to label_105dd9f08");
            }
            v5._8_8_ = v31;
            v12 = v5 as *mut *const ();
            v71 = __RNvXNtNtCs8Mbv00yxnRz_4core3fmt3numoNtB4_7Display3fmt;
            v72 = &mut v15 as *mut *const ();
            v73 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
            if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v11,0x10993bf38,0x10943cf7f,&mut v12) & 1 != 0 {
              /* kuna: unstructured goto to label_105dda6f4 */ panic!("kuna: unstructured goto to label_105dda6f4");
            }
          }
          v34 = v67._0_8_;
          if 0 <= (v67._0_8_ as i64) { // branch-flip
            v21 = v11._0_8_ as *mut i64;
            a1 = v11._8_8_;
            if v67._0_8_ == core::ptr::null_mut__ {
              v30 = 0x1 as *mut *const ();
// label_105dd9f94:
              v11._8_8_ = v34;
              v11._0_8_ = 0x8000000000000003 as *mut *const ();
              v67._8_8_ = v34 as u64;
              v67._0_8_ = v30;
              v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v17,&mut v18);
              v5._8_8_ = v65 as u64;
              v5._0_8_ = v18;
              v61._0_8_ = v66;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,v4,v24,v5,v11);
              v61._8_8_ = v74;
              v61._0_8_ = v73 as u64;
              v62 = v75;
              v63 = v76;
              v64 = v79;
              v5._8_8_ = v72 as u64;
              v5._0_8_ = v71 as u64;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v5);
              if v21 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1,v21,1);
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u64;
              if v22 != core::ptr::null_mut__ {
                *((v22 as i64 + 3) as *mut u32) = 0x6c616e69;
                *(v22 as *mut u32) = 0x6964726f;
                v18 = 7;
                v65 = v22;
                v66 = 7;
                v11._0_16_ = v7._0_16_;
                v67._0_8_ = (v53 as u64) as *mut *const ();
                v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v17,&mut v18);
                v5._8_8_ = v65 as u64;
                v5._0_8_ = v18;
                v61._0_8_ = v66;
                __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,v4,v24,v5,v11);
                v61._8_8_ = v74;
                v61._0_8_ = v73 as u64;
                v62 = v75;
                v63 = v76;
                v64 = v79;
                v5._8_8_ = v72 as u64;
                v5._0_8_ = v71 as u64;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v5);
                v11._0_16_ = v4._0_16_;
                v67._8_8_ = v56;
                v67._0_8_ = v55;
                v68._8_8_ = v58;
                v68._0_8_ = v57;
                v69._8_8_ = v17;
                v69._0_8_ = v59;
                v70 = v60;
                if v4._0_8_ == -1 {
                  /* kuna: unstructured goto to label_105dd9e0c */ panic!("kuna: unstructured goto to label_105dd9e0c");
                }
                __RINvXNtNtCsiplOEWqr4uH_10serde_json5value3serNtB5_5ValueNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeNtB3_10SerializerECs3D23YHuNlAj_7deltadb(&mut v12,v11);
                if v12 != 0xffffffffffffffff as *mut *const () {
                  /* kuna: unstructured goto to label_105dda0fc */ panic!("kuna: unstructured goto to label_105dda0fc");
                }
                /* kuna: unstructured goto to label_105dda5f8 */ panic!("kuna: unstructured goto to label_105dda5f8");
              }
              /* kuna: unstructured goto to label_105dda784 */ panic!("kuna: unstructured goto to label_105dda784");
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v24 = 1;
            v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v34,1) as *mut *const ();
            if v30 != core::ptr::null_mut__ {
              memcpy(v30,a1,v34 as u64);
              /* kuna: unstructured goto to label_105dd9f94 */ panic!("kuna: unstructured goto to label_105dd9f94");
            }
          }
          else {
// label_105dda210:
            v24 = 0;
            v34 = v67._0_8_;
          }
// label_105dda214:
          v30 = v35;
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v24,v34);
// label_105dda220:
          v11._0_8_ = 0x8000000000000000 as *mut *const ();
          v32 = 1;
          v29 = -1;
        }
        else {
          v11._0_8_ = 0xffffffffffffffff as *mut *const ();
          v30 = v35;
// label_105dd9e0c:
          v12 = 0x8000000000000000 as *mut *const ();
// label_105dda0fc:
          v62 = v74;
          v63 = v75;
          v64 = v78;
          v5._8_8_ = v71 as u64;
          v5._0_8_ = v12 as u64;
          v61._8_8_ = v73 as u64;
          v61._0_8_ = v72 as u64;
          v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v13,&mut v19);
          v4._8_8_ = v46 as u64;
          v4._0_8_ = v19;
          v55 = v47 as *mut *const ();
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,&mut v14,v24,v4,v5);
          v57 = v75;
          v58 = v76;
          v17 = v78;
          v59 = v77;
          v60 = v79;
          v4._8_8_ = v72 as u64;
          v4._0_8_ = v71 as u64;
          v56 = v74;
          v55 = v73;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v4);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v11);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut u64;
          if v22 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105dda76c */ panic!("kuna: unstructured goto to label_105dda76c");
          }
          *(&mut v22[1] as *mut u16) = 0x6469;
          *v22 = dat_1091dda7a;
          v4._8_8_ = v22 as u64;
          v4._0_8_ = 10;
          v55 = 0xa as *mut *const ();
          if *(&mut v36[0x21] as *mut u8) & 1 == 0 {
            /* kuna: unstructured goto to label_105dda220 */ panic!("kuna: unstructured goto to label_105dda220");
          }
          v5._0_16_ = *((v36 as i64 + 0x109) as *mut [u8; 16]);
          v11._0_16_ = ZEXT816(1) << 0x40;
          v9._8_8_ = 0;
          v9._0_8_ = v67._8_8_;
          v67._0_16_ = v9._0_16_ << 0x40;
          v72 = 0x60000020 as *mut *const ();
          v12 = v11 as *mut *const ();
          v71 = 0x10993bf38 as *mut *const ();
          if __RNvXs_NtCsghpBqRFaYSg_4uuid3fmtNtB6_4UuidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v5,&mut v12) != 0 {
            /* kuna: unstructured goto to label_105dda6f4 */ panic!("kuna: unstructured goto to label_105dda6f4");
          }
          v29 = v11._0_8_ as i64;
          v21 = v11._8_8_ as *mut i64;
          if v11._0_8_ != 0xffffffffffffffff as *mut *const () { // branch-flip
            v34 = v67._0_8_;
            v35 = v30;
            if (v67._0_8_ as i64) <= -1 {
              /* kuna: unstructured goto to label_105dda210 */ panic!("kuna: unstructured goto to label_105dda210");
            }
            if v67._0_8_ != core::ptr::null_mut__ { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v24 = 1;
              v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v34,1) as *mut *const ();
              if v27 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105dda214 */ panic!("kuna: unstructured goto to label_105dda214");
              }
              memcpy(v27,v21,v34 as u64);
              v32 = 0;
              v11._0_8_ = 0x8000000000000003 as *mut *const ();
              v30 = v27;
            }
            else {
              v32 = 0;
              v11._0_8_ = 0x8000000000000003 as *mut *const ();
              v30 = 0x1 as *mut *const ();
            }
          }
          else {
            v11._0_8_ = 0x8000000000000000 as *mut *const ();
            v32 = 1;
          }
        }
        v11._8_8_ = v34;
        v67._8_8_ = v34 as u64;
        v67._0_8_ = v30;
        v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v13,v4);
        v5._0_16_ = v4._0_16_;
        v61._0_8_ = v55 as u64;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,&mut v14,v24,v5,v11);
        v61._8_8_ = v74;
        v61._0_8_ = v73 as u64;
        v62 = v75;
        v63 = v76;
        v64 = v79;
        v5._8_8_ = v72 as u64;
        v5._0_8_ = v71 as u64;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v5);
        if (!v32 && (v29 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v29,1);
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut [u8; 16];
        if v28 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105dda7c0 */ panic!("kuna: unstructured goto to label_105dda7c0");
        }
        *(v28[1] as *mut u16) = 0x736e;
        *v28 = dat_1091dda84;
        v15 = 0x12;
        v48 = ((v28 as u64) >> 8) as [u8; 7];
        v16 = v28 as u8;
        v50 = 0;
        v49 = 0x12;
        v35 = v36[0xd] as *mut *const ();
        v29 = v35 as i64 * 0x48;
        if v35 <= (0x1c71c71c71c71c7 as *mut *const ()) {
          /* kuna: unstructured goto to label_105dda368 */ panic!("kuna: unstructured goto to label_105dda368");
        }
        v24 = 0;
        /* kuna: unstructured goto to label_105dda35c */ panic!("kuna: unstructured goto to label_105dda35c");
      }
    }
    else {
      v2 = (*(&mut a1[9] as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*(&mut a1[9] as *mut u64) & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v31 = v2 >> 0x20 | v2 << 0x20;
      v2 = (*(&mut a1[0x11] as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*(&mut a1[0x11] as *mut u64) & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v5._0_8_ = v2 >> 0x20 | v2 << 0x20;
      if !CARRY8(!(v31 + (v5._0_8_ > 999)),(v5._0_8_ <= 999) as u64) {
        /* kuna: unstructured goto to label_105dd96d4 */ panic!("kuna: unstructured goto to label_105dd96d4");
      }
      v5._8_8_ = v31;
      v12 = v5 as *mut *const ();
      v71 = __RNvXNtNtCs8Mbv00yxnRz_4core3fmt3numoNtB4_7Display3fmt;
      v73 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v11,0x10993bf38,0x10943cf7f,&mut v12) & 1 == 0 {
        /* kuna: unstructured goto to label_105dd9714 */ panic!("kuna: unstructured goto to label_105dd9714");
      }
    }
// label_105dda6f4:
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1091ddc99,0x37,v20,0x10993bc40,0x10993bf68);
// label_105dda718:
    v8._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v45 = SUB168(v8._0_16_,8);
    v13 = SUB168(v8._0_16_,0);
    v21[1] = v45 as i64;
    *(&mut v21[2] as *mut u8) = 1;
    v38 = a0;
  }
// label_105dda778:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
// label_105dda784:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,7);
// label_105dda790:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v34);
// label_105dda79c:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xf);
// label_105dda7a8:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11);
// label_105dda7b4:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
// label_105dda7c0:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12);
// label_105dda7cc:
  v12 = v71;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueretained_insertion_range_splits_a_UTF_8_characterretained_insertion_ranges_must_be_ordered__disjoint__and_within_the_payloadcaptured_payload_would_replace_existing_inline_backingcaptured_payload_would_replace_existing_merge_backingretained_insertion_source_range_overflowedretained_insertion_stored_range_overflowedretained_insertion_stored_range_splits_a_UTF_8_characterretained_insertion_stored_range_exceeds_its_byte_storageretained_insertion_source_range_exceeds_its_logical_extentretained_insertion_runs_must_be_ordered_and_disjointretained_insertion_run_must_not_be_emptyselected_insertion_backing_is_unboundedinsertion_extent_overflowedinsertion_extent_splits_a_UTF_8_characterinsertion_extent_exceeds_its_byte_storagea_complete_insertion_payload_must_be_retainablesparse_overlay_patch_addresses_past_its_base_overlay_s_visible_extentunbounded_sparse_overlay_base_run_is_not_the_final_runedit_range_outside_parentedit_range_outside_receivermissing_anchormissing_deleted_textinvalid_content_projectionambiguous_alias_mappinginvalid_alias_mappinginvalid_edit_mappingedit_countedit_indexedit_rangeparent_positionreceiver_position_,0x2b,&mut v12,0x10993ab00,0x10993bd38);
  /* kuna: unstructured goto to label_105dda7f8 */ panic!("kuna: unstructured goto to label_105dda7f8");
  loop {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v24 = 8;
    v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v29,8) as *mut [u8; 16];
    v34 = v35;
    if v28 != core::ptr::null_mut__ {
      break;
    }
// label_105dda35c:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v24,v29);
// label_105dda368:
    v22 = v36[0xc] as *mut u64;
    if v29 == 0 {
      v28 = 0x8 as *mut [u8; 16];
      v34 = core::ptr::null_mut__;
      break;
    }
  }
  if v35 != core::ptr::null_mut__ {
    v33 = v28;
    v30 = v35;
    loop {
      v2 = v22[1];
      v3 = *v22 as *mut u64;
      if (v22[4] as u64) <= 1 {
        v2 = v22[4];
        v3 = v22;
      }
      __RINvNvMsi_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB8_22InvalidFragmentLineage19diagnostic_metadata3idsNtNtBa_7history12DeltaBatchIdINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtB2f_5slice4iter4IterB1D_EEEBa_(&mut v12,v3,&mut v3[v2 * 4]);
      *(v33[1] as *mut *mut *const ()) = v72;
      *(&mut v33[1][8] as *mut *mut *const ()) = v73;
      *(v33[2] as *mut i64) = v74;
      *(&mut v33[2][8] as *mut i64) = v75;
      *(v33[3] as *mut i64) = v76;
      *(&mut v33[3][8] as *mut u64) = v77;
      *(v33[4] as *mut i64) = v78;
      v6._8_8_ = v71 as u64;
      v6._0_8_ = v12 as u64;
      *v33 = v6._0_16_;
      v22 = &mut v22[5];
      v30 = &mut v30[-1];
      v33 = &mut v33[4][8] as *mut [u8; 16];
      if !(v30 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  v4._8_8_ = v28 as u64;
  v4._0_8_ = v34 as u64;
  v55 = v35;
  __RINvYNtNtNtCsiplOEWqr4uH_10serde_json5value3ser10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer11collect_seqRINtNtCshxvaOLs88l5_5alloc3vec3VecNtB7_5ValueEECs3D23YHuNlAj_7deltadb(&mut v12,v4);
  if v12 == 0xffffffffffffffff as *mut *const () {
    v11._0_8_ = v71;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueretained_insertion_range_splits_a_UTF_8_characterretained_insertion_ranges_must_be_ordered__disjoint__and_within_the_payloadcaptured_payload_would_replace_existing_inline_backingcaptured_payload_would_replace_existing_merge_backingretained_insertion_source_range_overflowedretained_insertion_stored_range_overflowedretained_insertion_stored_range_splits_a_UTF_8_characterretained_insertion_stored_range_exceeds_its_byte_storageretained_insertion_source_range_exceeds_its_logical_extentretained_insertion_runs_must_be_ordered_and_disjointretained_insertion_run_must_not_be_emptyselected_insertion_backing_is_unboundedinsertion_extent_overflowedinsertion_extent_splits_a_UTF_8_characterinsertion_extent_exceeds_its_byte_storagea_complete_insertion_payload_must_be_retainablesparse_overlay_patch_addresses_past_its_base_overlay_s_visible_extentunbounded_sparse_overlay_base_run_is_not_the_final_runedit_range_outside_parentedit_range_outside_receivermissing_anchormissing_deleted_textinvalid_content_projectionambiguous_alias_mappinginvalid_alias_mappinginvalid_edit_mappingedit_countedit_indexedit_rangeparent_positionreceiver_position_,0x2b,v11,0x10993ab00,0x10993bd38);
// label_105dda76c:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
    /* kuna: unstructured goto to label_105dda778 */ panic!("kuna: unstructured goto to label_105dda778");
  }
  v68._8_8_ = v75;
  v68._0_8_ = v74;
  v69._8_8_ = v77;
  v69._0_8_ = v76;
  v70 = v78;
  v11._8_8_ = v71;
  v11._0_8_ = v12;
  v67._8_8_ = v73 as u64;
  v67._0_8_ = v72;
  v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v13,&mut v15);
  v8._0_16_ = v61._0_16_;
  v5[8] = v16;
  v5._0_8_ = v15;
  v5._9_7_ = v48;
  v61._1_7_ = v50;
  v61[0] = v49;
  v61._8_8_ = SUB168(v8._0_16_,8);
  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,&mut v14,v24,v5,v11);
  v61._8_8_ = v74;
  v61._0_8_ = v73 as u64;
  v62 = v75;
  v63 = v76;
  v64 = v79;
  v5._8_8_ = v72 as u64;
  v5._0_8_ = v71 as u64;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v5);
  if v35 != core::ptr::null_mut__ {
    v33 = v28;
    loop {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs3D23YHuNlAj_7deltadb(v33);
      v33 = &mut v33[4][8] as *mut [u8; 16];
      v35 = &mut v35[-1];
      if !(v35 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v34 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v34 as i64 * 0x48,8);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17,1) as *mut u64;
  if v22 != core::ptr::null_mut__ {
    *v22 = dat_1091dda96;
    v22[1] = CONCAT17(dat_1091ddaa5,dat_1091dda9e);
    *((v22 as i64 + 0xf) as *mut u64) = CONCAT71(dat_1091ddaa6,dat_1091ddaa5);
    v4._8_8_ = v22 as u64;
    v4._0_8_ = 0x17;
    v55 = 0x17 as *mut *const ();
    v11._0_16_ = v7._0_16_;
    v67._0_8_ = v36[0x20] as *mut *const ();
    v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v13,v4);
    v5._0_16_ = v4._0_16_;
    v61._0_8_ = v55 as u64;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,&mut v14,v24,v5,v11);
    v61._8_8_ = v74;
    v61._0_8_ = v73 as u64;
    v62 = v75;
    v63 = v76;
    v64 = v79;
    v5._8_8_ = v72 as u64;
    v5._0_8_ = v71 as u64;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v5);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x13,1) as *mut [u8; 16];
    if v28 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x13); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *(&mut (*v28)[0xf] as *mut u32) = 0x6e6f6973;
    *v28 = dat_1091ddaad;
    v15 = 0x13;
    v48 = ((v28 as u64) >> 8) as [u8; 7];
    v16 = v28 as u8;
    v50 = 0;
    v49 = 0x13;
    if *(&mut v36[5] as *mut u32) & 1 != 0 { // branch-flip
      v2 = v36[7];
      v21 = v36[6] as *mut i64;
      if (v36[10] as u64) <= 1 {
        v2 = v36[10];
        v21 = &mut v36[6];
      }
      __RINvNvMsi_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB8_22InvalidFragmentLineage19diagnostic_metadata3idsNtNtBa_7history12DeltaBatchIdINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtB2f_5slice4iter4IterB1D_EEEBa_(v11,v21,&mut v21[v2 * 4]);
      if v11._0_8_ != 0xffffffffffffffff as *mut *const () {
        __RINvXNtNtCsiplOEWqr4uH_10serde_json5value3serNtB5_5ValueNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeNtB3_10SerializerECs3D23YHuNlAj_7deltadb(&mut v12,v11);
        if v12 != 0xffffffffffffffff as *mut *const () {
          /* kuna: unstructured goto to label_105dda634 */ panic!("kuna: unstructured goto to label_105dda634");
        }
// label_105dda5f8:
        v5._0_8_ = v71 as u64;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueretained_insertion_range_splits_a_UTF_8_characterretained_insertion_ranges_must_be_ordered__disjoint__and_within_the_payloadcaptured_payload_would_replace_existing_inline_backingcaptured_payload_would_replace_existing_merge_backingretained_insertion_source_range_overflowedretained_insertion_stored_range_overflowedretained_insertion_stored_range_splits_a_UTF_8_characterretained_insertion_stored_range_exceeds_its_byte_storageretained_insertion_source_range_exceeds_its_logical_extentretained_insertion_runs_must_be_ordered_and_disjointretained_insertion_run_must_not_be_emptyselected_insertion_backing_is_unboundedinsertion_extent_overflowedinsertion_extent_splits_a_UTF_8_characterinsertion_extent_exceeds_its_byte_storagea_complete_insertion_payload_must_be_retainablesparse_overlay_patch_addresses_past_its_base_overlay_s_visible_extentunbounded_sparse_overlay_base_run_is_not_the_final_runedit_range_outside_parentedit_range_outside_receivermissing_anchormissing_deleted_textinvalid_content_projectionambiguous_alias_mappinginvalid_alias_mappinginvalid_edit_mappingedit_countedit_indexedit_rangeparent_positionreceiver_position_,0x2b,v5,0x10993ab00,0x10993bd38);
        v11._0_8_ = 0xffffffffffffffff as *mut *const (); // crossjump-dupe
      }
    }
    else {
      v11._0_8_ = 0xffffffffffffffff as *mut *const ();
    }
    v12 = 0x8000000000000000 as *mut *const ();
// label_105dda634:
    v62 = v74;
    v63 = v75;
    v64 = v78;
    v5._8_8_ = v71 as u64;
    v5._0_8_ = v12 as u64;
    v61._8_8_ = v73 as u64;
    v61._0_8_ = v72 as u64;
    v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v13,&mut v15);
    v4[8] = v16;
    v4._0_8_ = v15;
    v4._9_7_ = v48;
    v55 = CONCAT71(v50,v49) as u64;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs3D23YHuNlAj_7deltadb(&mut v12,&mut v14,v24,v4,v5);
    v57 = v75;
    v58 = v76;
    v17 = v78;
    v59 = v77;
    v60 = v79;
    v4._8_8_ = v72 as u64;
    v4._0_8_ = v71 as u64;
    v56 = v74;
    v55 = v73;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v4);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs3D23YHuNlAj_7deltadb(v11);
    v38[4] = v43._8_8_ as *mut *const ();
    v38[5] = v44._0_8_ as *mut *const ();
    v38[6] = v44._8_8_ as *mut *const ();
    v38[7] = v13;
    v38[8] = v45;
    *v38 = v14;
    v38[1] = v41;
    v38[2] = v42;
    v38[3] = v43._0_8_ as *mut *const ();
    return;
  }
// label_105dda7f8:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x13);
}