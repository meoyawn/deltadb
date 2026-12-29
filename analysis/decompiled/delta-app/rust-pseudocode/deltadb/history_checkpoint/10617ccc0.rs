// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::history_checkpoint::HistoryCheckpoint>::deserialize_versioned
// Address: 0x10617ccc0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_17HistoryCheckpoint21deserialize_versioned(mut a0: *mut struct_1, mut a1: *mut i64, mut a2: u64, mut a3: u64, mut a4: *mut *const (), mut a5: u64, mut a6: *mut *mut u8) // return-dupe x2
{
  let mut v1: *mut *mut u8; // stack - 0x1e8 | stack - 0xa8 | x14 | x9
  let mut v2: u32; // stack - 0x94 | stack - 0xb4 | w21 | w9
  let mut v3: u32; // tmp
  let mut v4: bool; // tmp
  let mut v5: bool; // tmp
  let mut v6: bool; // w23
  let mut v7: bool; // tmp
  let mut v8: *mut *mut u8; // stack - 0x188 | stack - 0x200 | stack - 0x94 | stack - 0x98 | stack - 0xb4 | stack - 0xb8 | w13 | w21 | w8 | w9 | x10 | x21 | x24 | x26 | x27 | x28 | x4
  let mut v9: *mut i64; // stack - 0x198 | x0 | x10 | x9
  let mut v10: *mut *mut u8; // stack - 0x138 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x1d8 | x15 | x2 | x21 | x23 | x24 | x8 | x9
  let mut v11: [u8; 17]; // stack - 0x16b
  let mut v12: [u8; 17]; // stack - 0x15a
  let mut v13: [u8; 17]; // stack - 0x149
  let mut v14: *mut *mut u8; // d0 | stack - 0x138 | stack - 0x1a8 | stack - 0x98 | stack - 0xb8 | x21 | x24 | x8
  let mut v15: [u8; 17]; // stack - 0x11d
  let mut v16: [u8; 17]; // stack - 0x10c
  let mut v17: *mut u8; // stack - 0xc8
  let mut v18: *mut *mut u8; // stack - 0x188 | stack - 0x200 | stack - 0xb8 | x10 | x21 | x24 | x26 | x4
  let mut v19: [u8; 17]; // stack - 0xfb
  let mut v20: [u8; 17]; // stack - 0xea
  let mut v21: [u8; 17]; // stack - 0xd9
  let mut v22: bool; // tmpzr | w21 | w23 | zr
  let mut v23: *mut *const (); // stack - 0x130 | stack - 0x180 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x1c8 | stack - 0x1e0 | stack - 0x208 | stack - 0xb0 | x0 | x1 | x12 | x15 | x16 | x20 | x23 | x24 | x25 | x27 | x3 | x8
  let mut v24: *mut *const (); // stack - 0x130 | stack - 0x1c8 | x1 | x20 | x23 | x25
  let mut v25: *mut *mut u8; // stack - 0x188 | stack - 0x200 | stack - 0xb8 | x10 | x21 | x23 | x24 | x26 | x28 | x4
  let mut v26: *mut i64; // stack - 0x198 | x9
  let mut v27: *mut *mut u8; // stack - 0x138 | stack - 0x1d8 | x2 | x21 | x26 | x9
  let mut v28: *mut *const (); // x11
  let mut v29: *mut *const (); // q0 | stack - 0x130 | stack - 0x1c0 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x90 | stack - 0xb0 | x0 | x1 | x11 | x12 | x20 | x23 | x25 | x27
  let mut v30: *mut *const (); // x12
  let mut v31: *mut *const (); // x12
  let mut v32: *mut *const (); // x12
  let mut v33: *mut *const (); // x12
  let mut v34: *mut *const (); // x12
  let mut v35: u32; // w13
  let mut v36: u32; // w13
  let mut v37: u32; // w13
  let mut v38: u32; // stack - 0x1e0 | stack - 0xb4 | w13 | w8
  let mut v39: u32; // w13
  let mut v40: *mut *mut u8; // x14
  let mut v41: *mut *mut u8; // x14
  let mut v42: *mut *mut u8; // x14
  let mut v43: *mut *mut u8; // stack - 0x1e8 | stack - 0xa8 | stack - 0xb8 | x13 | x14 | x26
  let mut v44: *mut *mut u8; // x14
  let mut v45: *mut *mut u8; // x14
  let mut v46: *mut *mut u8; // x17
  let mut v47: *mut *mut u8; // x17
  let mut v48: *mut *mut u8; // x17
  let mut v49: *mut *mut u8; // stack - 0x210 | stack - 0xa8 | stack - 0xb8 | x17 | x28
  let mut v50: *mut *mut u8; // x17
  let mut v51: *mut *mut u8; // x17
  let mut v52: *mut *mut u8; // x17
  let mut v53: *mut *const (); // stack - 0x128 | stack - 0x130 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x1c8 | x1 | x11 | x16 | x20 | x24 | x8
  let mut v54: i32; // w21
  let mut v55: *mut *const (); // stack - 0x1e0 | stack - 0x1f8 | stack - 0xb0 | x0 | x10 | x21 | x3
  let mut v56: *mut *const (); // stack - 0x128 | x22 | x23
  let mut v57: *mut *const (); // stack - 0x128 | x22 | x23
  let mut v58: bool; // w23 | w24 | w28
  let mut v59: *mut *mut u8; // stack - 0x178 | stack - 0x188 | stack - 0x1f0 | stack - 0x200 | stack - 0xa8 | stack - 0xb8 | x10 | x21 | x24 | x26 | x28 | x4 | x5
  let mut v60: *mut *const (); // stack - 0x128 | stack - 0x88 | x11 | x25
  let mut v61: *mut *mut u8; // stack - 0xb8 | x14 | x26 | x27
  let mut v62: *mut *mut u8; // stack - 0x210 | stack - 0xa8 | stack - 0xb8 | x16 | x17 | x27
  let mut v63: *mut *mut u8; // stack - 0x178 | stack - 0x188 | stack - 0x1f0 | stack - 0x200 | stack - 0xa8 | stack - 0xb8 | x10 | x21 | x24 | x26 | x28 | x3 | x4 | x5
  let mut v64: [u8; 16]; // x1:x0
  let mut v65: *mut *const (); // stack - 0x180 | stack - 0x208 | stack - 0xb0 | x0
  let mut v66: *mut *const (); // stack - 0x180 | stack - 0x1b8 | stack - 0x1e0 | stack - 0x208 | stack - 0xb0 | x0 | x12 | x27 | x3 | x8
  let mut v67: *mut *const (); // stack - 0x1d0 | stack - 0xb0 | x0 | x12 | x23 | x27
  let mut v68: *mut *const (); // stack - 0x130 | stack - 0x1c8 | x1 | x20 | x23 | x25
  let mut v69: *mut *const (); // q0 | stack - 0x130 | stack - 0x1c0 | stack - 0x90 | x11 | x20 | x8
  let mut v70: *mut *const (); // stack - 0x1b8 | stack - 0xb0 | x15 | x27 | x8
  let mut v71: *mut *const (); // stack - 0x130 | stack - 0x1b0 | x16 | x20 | x24 | x8
  let mut v72: *mut *mut u8; // d0 | stack - 0x138 | stack - 0x1a8 | stack - 0x98 | stack - 0xa8 | x0 | x21 | x24 | x27 | x8
  let mut v73: *mut *mut u8; // stack - 0x138 | stack - 0x1a0 | x15 | x23 | x24 | x8
  let mut v74: u64; // stack - 0x190 | x1 | x8
  let mut v75: *mut *const (); // stack - 0x180 | stack - 0x208 | stack - 0xb0 | x0
  let mut v76: *mut *mut u8; // stack - 0x178 | stack - 0x1f0 | stack - 0xa8 | x24 | x28 | x5
  let mut v77: *mut *const (); // stack - 0x130 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x1c8 | x1 | x11 | x16 | x20 | x24 | x8
  let mut v78: *mut *const (); // stack - 0x128 | stack - 0x130 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x1c8 | x1 | x11 | x16 | x20 | x22 | x23 | x24 | x25 | x8
  let mut v79: u64; // stack - 0xc0
  let mut v80: *mut *const (); // stack - 0x180 | stack - 0x1b8 | stack - 0x1e0 | stack - 0x208 | stack - 0xb0 | x0 | x10 | x12 | x27 | x3 | x8
  let mut v81: *mut *mut u8; // stack - 0x178 | stack - 0x1a8 | stack - 0x1f0 | stack - 0xa8 | x0 | x14 | x17 | x24 | x27 | x28 | x5
  let mut v82: *mut *const (); // stack - 0x130 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x1c8 | stack - 0xa0 | x1 | x11 | x16 | x20 | x24 | x8
  let mut v83: *mut *const (); // q0 | stack - 0x130 | stack - 0x1c0 | stack - 0x90 | stack - 0xb0 | x10 | x11 | x20
  let mut v84: u64; // stack - 0x88
  let mut v85: *mut *const (); // stack - 0x80
  
  v9 = a1;
  v74 = a2;
  if a2 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v14);
    v23 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb(0x1092163e0 as *mut u8,0x1b,&mut v14) as *mut *const ();
    /* kuna: unstructured goto to label_10617cff4 */ panic!("kuna: unstructured goto to label_10617cff4");
  }
  if *(a1 as *mut u8) == b'D' {
    if 8 <= a2 {
      if *a1 != 0x54504b4341544c44 {
        v23 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1092163fb as *mut u8,0x2c) as *mut *const ();
        /* kuna: unstructured goto to label_10617cff4 */ panic!("kuna: unstructured goto to label_10617cff4");
      }
      v74 = a2 - 0xc;
      if 0xc <= a2 {
        v2 = *(&mut a1[1] as *mut u32);
        v9 = (a1 as i64 + 0xc) as *mut i64;
        v3 = (v2 & 0xff00ff00) >> 8 | (v2 & 0xff00ff) << 8;
        v8 = CONCAT44(v8._4_4_,v3 >> 0x10 | v3 << 0x10) as *mut *mut u8;
        if v2 != 0x1000000 {
          v14 = &mut v8 as *mut *mut u8;
          v83 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
          v84 = 0x107dc86c0;
          v85 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
          v23 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109439f82,&mut v14) as *mut *const ();
          /* kuna: unstructured goto to label_10617cff4 */ panic!("kuna: unstructured goto to label_10617cff4");
        }
        /* kuna: unstructured goto to label_10617cd44 */ panic!("kuna: unstructured goto to label_10617cd44");
      }
    }
    v74 = a2;
    v23 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs3D23YHuNlAj_7deltadb(0x109947bd0) as *mut *const ();
// label_10617cff4:
    (*a0).field_0x0 = 0xffffffffffffffff as *mut *mut u8;
    (*a0).field_0x8 = v23;
    return;
  }
// label_10617cd44:
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&mut v8,&mut v9);
  v2 = v8._4_4_;
  if v8 as u8 != 0xff {
    v14 = v8;
    v83 = v80;
    v72 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&mut v14) as *mut *const ();
    /* kuna: unstructured goto to label_10617d704 */ panic!("kuna: unstructured goto to label_10617d704");
  }
  v18 = 0xffffffffffffffff as *mut *mut u8;
  if v8._4_4_ != 0 { // branch-flip
    v11[0] = 0;
    v64 = __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointRegisterENtB6_9Versioned16decode_versionedRShEB15_(&mut v10,&mut v9,v11);
    v23 = v77;
    v73 = v10;
    v65 = SUB168(v64,0);
    if v10 != 0xffffffffffffffff as *mut *mut u8 {
      v56 = v78;
      if v2 == 1 {
        v22 = 0;
        v25 = 0xffffffffffffffff as *mut *mut u8;
        v72 = 0xffffffffffffffff as *mut *mut u8;
        v61 = 0xffffffffffffffff as *mut *mut u8;
        v62 = 0xffffffffffffffff as *mut *mut u8;
        v63 = 0xffffffffffffffff as *mut *mut u8;
        v24 = SUB168(v64,8);
        v27 = 0xffffffffffffffff as *mut *mut u8;
        v29 = v28;
        v67 = v30;
        v43 = v40;
        v49 = v46;
        v38 = v35;
// label_10617ce5c:
        if v72 != 0xffffffffffffffff as *mut *mut u8 { // branch-flip
          v14 = v72;
          v83 = v29;
          if v27 != 0xffffffffffffffff as *mut *mut u8 {
            if v25 != 0xffffffffffffffff as *mut *mut u8 {
              if !v22 {
                v38 = 0;
              }
              v22 = v61 != 0xffffffffffffffff as *mut *mut u8;
              (*a0).field_0x18 = v72;
              (*a0).field_0x20 = v29;
              v1 = core::ptr::null_mut__;
              if v22 {
                v1 = v43;
              }
              v29 = 0x8 as *mut *const ();
              if v22 {
                v29 = v67;
              }
              v43 = core::ptr::null_mut__;
              if v22 {
                v43 = v61;
              }
              v22 = v62 != 0xffffffffffffffff as *mut *mut u8;
              v61 = core::ptr::null_mut__;
              if v22 {
                v61 = v62;
              }
              (*a0).field_0x0 = v73;
              (*a0).field_0x8 = v23;
              v23 = 0x8 as *mut *const ();
              if v22 {
                v23 = v70;
              }
              v62 = core::ptr::null_mut__;
              if v22 {
                v62 = v49;
              }
              (*a0).field_0x10 = v56;
              v22 = v63 != 0xffffffffffffffff as *mut *mut u8;
              v49 = core::ptr::null_mut__;
              if v22 {
                v49 = v63;
              }
              v55 = 0x8 as *mut *const ();
              if v22 {
                v55 = a4;
              }
              v63 = core::ptr::null_mut__;
              if v22 {
                v63 = v59;
              }
              (*a0).field_0x28 = v60;
              (*a0).field_0x30 = v27;
              (*a0).field_0x38 = v24;
              (*a0).field_0x40 = v53;
              (*a0).field_0x48 = v25;
              (*a0).field_0x50 = v65;
              (*a0).field_0x58 = a6;
              (*a0).field_0x60 = v43;
              (*a0).field_0x68 = v29;
              (*a0).field_0x70 = v1;
              (*a0).field_0x78 = v61;
              (*a0).field_0x80 = v23;
              (*a0).field_0x88 = v62;
              (*a0).field_0x90 = v49;
              (*a0).field_0x98 = v55;
              (*a0).field_0xa0 = v63;
              (*a0).field_0xa8 = v38;
              return;
            }
            v72 = __RNCINvXs2N_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsb_0Bb_() as *mut *const ();
            if v53 != core::ptr::null_mut__ {
              v29 = v24;
              loop {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtBG_5delta7DeltaIdEEBG_(v29);
                v29 = &mut v29[0xe0];
                v53 = &mut v53[-1];
                if !(v53 != core::ptr::null_mut__) {
                  break;
                }
              }
            }
            if v27 != core::ptr::null_mut__ { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v27 as i64 * 0xe0,8);
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointMapEntryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v14);
            }
            else {
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointMapEntryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v14);
            }
            if v14 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,(v14 as i64) << 7,8);
            }
            if v56 != core::ptr::null_mut__ {
              v29 = &mut v23[0x58];
              loop {
                (**((*(&mut v29[-0x18] as *mut i64) + 0x20) as *mut *mut *const ()))(*(v29 as *mut u64),*(&mut v29[-0x10] as *mut u64),*(&mut v29[-8] as *mut u64));
                v29 = &mut v29[0x60];
                v56 = &mut v56[-1];
                if !(v56 != core::ptr::null_mut__) {
                  break;
                }
              }
            }
            if v73 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v73 as i64 * 0x60,8);
            }
            if 1 <= (v63 as i64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a4,v63 as i64 * 0x38,8);
            }
            if 1 <= (v62 as i64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,v62 as i64 * 0x38,8);
            }
            if 1 <= (v61 as i64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,(v61 as i64) << 5,8);
            }
            /* kuna: unstructured goto to label_10617d704 */ panic!("kuna: unstructured goto to label_10617d704");
          }
          v66 = __RNCINvXs2N_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsa_0Bb_() as *mut *const ();
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointMapEntryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v14);
          if v72 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,(v72 as i64) << 7,8);
          }
          if v56 != core::ptr::null_mut__ {
            v55 = &mut v23[0x58];
            v57 = v56;
            loop {
              (**((*(&mut v55[-0x18] as *mut i64) + 0x20) as *mut *mut *const ()))(*(v55 as *mut u64),*(&mut v55[-0x10] as *mut u64),*(&mut v55[-8] as *mut u64));
              v55 = &mut v55[0x60];
              v57 = &mut v57[-1];
              if !(v57 != core::ptr::null_mut__) {
                break;
              }
            }
          }
          if v73 != core::ptr::null_mut__ { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v73 as i64 * 0x60,8);
          }
          else {
            v73 = core::ptr::null_mut__;
          }
          v58 = 0;
          v27 = 0xffffffffffffffff as *mut *mut u8;
        }
        else {
          v66 = __RNCINvXs2i_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsf_0Bb_() as *mut *const ();
          if v56 != core::ptr::null_mut__ {
            v55 = &mut v23[0x58];
            v57 = v56;
            loop {
              (**((*(&mut v55[-0x18] as *mut i64) + 0x20) as *mut *mut *const ()))(*(v55 as *mut u64),*(&mut v55[-0x10] as *mut u64),*(&mut v55[-8] as *mut u64));
              v55 = &mut v55[0x60];
              v57 = &mut v57[-1];
              if !(v57 != core::ptr::null_mut__) {
                break;
              }
            }
          }
          if v73 != core::ptr::null_mut__ { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v73 as i64 * 0x60,8);
          }
          else {
            v73 = core::ptr::null_mut__;
          }
          v58 = 1;
          v72 = 0xffffffffffffffff as *mut *mut u8;
        }
        v4 = 0;
        v5 = 0;
        v22 = 0;
        v55 = v66;
        v69 = v29;
        v68 = v24;
// label_10617d93c:
        v71 = v23;
        if 1 <= (v63 as i64) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a4,v63 as i64 * 0x38,8);
          v66 = v55;
          v4 = v5;
        }
        /* kuna: unstructured goto to label_10617d300 */ panic!("kuna: unstructured goto to label_10617d300");
      }
      v71 = v77;
      v12[0] = 0;
      v64 = __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointMapEntryENtB6_9Versioned16decode_versionedRShEB15_(&mut v10,&mut v9,v12);
      v29 = v77;
      v72 = v10;
      v24 = SUB168(v64,8);
      v65 = SUB168(v64,0);
      if v10 == 0xffffffffffffffff as *mut *mut u8 {
        v17 = _deltadb::history_checkpoint::HistoryCheckpointdeltadb::history::HistoryIddeltadb::history_checkpoint::CheckpointScratchBufferdeltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId_;
        v79 = 0x2e;
        v14 = &mut v17;
        v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v8,0x109430929,&mut v14);
        v82 = v77;
        v14 = 0xffffffffffffffff as *mut *mut u8;
        v80 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&mut v8,&mut v14) as *mut *const ();
        v10 = 0xffffffffffffffff as *mut *mut u8;
        v72 = 0xffffffffffffffff as *mut *mut u8;
        v78 = v77;
        /* kuna: unstructured goto to label_10617d608 */ panic!("kuna: unstructured goto to label_10617d608");
      }
      v60 = v78;
      if v2 < 3 {
        v22 = 0;
        v25 = 0xffffffffffffffff as *mut *mut u8;
        v27 = 0xffffffffffffffff as *mut *mut u8;
        v61 = 0xffffffffffffffff as *mut *mut u8;
        v62 = 0xffffffffffffffff as *mut *mut u8;
        v63 = 0xffffffffffffffff as *mut *mut u8;
        v67 = v31;
        v43 = v41;
        v49 = v47;
        v38 = v36;
        /* kuna: unstructured goto to label_10617ce5c */ panic!("kuna: unstructured goto to label_10617ce5c");
      }
      v69 = v77;
      v13[0] = 0;
      v65 = __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint33HistoryCheckpointScratchBufferRefENtB6_9Versioned16decode_versionedRShEB15_(&mut v10,&mut v9,v13) as *mut *const ();
      if v10 == 0xffffffffffffffff as *mut *mut u8 {
        v17 = _deltadb::history_checkpoint::HistoryCheckpointdeltadb::history::HistoryIddeltadb::history_checkpoint::CheckpointScratchBufferdeltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId_;
        v79 = 0x2e;
        v14 = &mut v17;
        v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v8,0x109430141,&mut v14);
        v82 = v77;
        v14 = 0xffffffffffffffff as *mut *mut u8;
        v80 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&mut v8,&mut v14) as *mut *const ();
        v10 = 0xffffffffffffffff as *mut *mut u8;
        v78 = v77;
        /* kuna: unstructured goto to label_10617d608 */ panic!("kuna: unstructured goto to label_10617d608");
      }
      v24 = v77;
      v27 = v10;
      v53 = v78;
      if v2 == 3 {
        v22 = 0;
        v25 = 0xffffffffffffffff as *mut *mut u8;
        v61 = 0xffffffffffffffff as *mut *mut u8;
        v62 = 0xffffffffffffffff as *mut *mut u8;
        v63 = 0xffffffffffffffff as *mut *mut u8;
        v67 = v32;
        v43 = v42;
        v49 = v48;
        v38 = v37;
        /* kuna: unstructured goto to label_10617ce5c */ panic!("kuna: unstructured goto to label_10617ce5c");
      }
      v68 = v77;
      v15[0] = 0;
      __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointWorktreeENtB6_9Versioned16decode_versionedRShEB15_(&mut v14,&mut v9,v15);
      __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointWorktreeENtB5_5ErrorEINtB5_7ContextB1a_B2T_E12with_contextNtNtB1f_6string6StringNCINvXs2i_B1J_NtB1J_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB1J_23CheckpointHashingReaderEEs5_0EB1L_(&mut v8,&mut v14);
      v65 = v80;
      v25 = v8;
      if v8 == 0xffffffffffffffff as *mut *mut u8 {
        /* kuna: unstructured goto to label_10617d608 */ panic!("kuna: unstructured goto to label_10617d608");
      }
      a6 = v81;
      v76 = v81;
      v18 = v8;
      v75 = v80;
      v67 = v33;
      v43 = v44;
      v49 = v50;
      v38 = v39;
      if v2 < 5 {
        v22 = 0;
        v61 = 0xffffffffffffffff as *mut *mut u8;
        v62 = 0xffffffffffffffff as *mut *mut u8;
        v63 = 0xffffffffffffffff as *mut *mut u8;
        v18 = v8;
        v75 = v80;
        /* kuna: unstructured goto to label_10617ce5c */ panic!("kuna: unstructured goto to label_10617ce5c");
      }
      if v74 != 0 { // branch-flip
        v26 = (v9 as i64 + 1) as *mut i64;
        v22 = *(v9 as *mut u8) != 0xc0;
        if !v22 {
          v74 -= 1;
          v9 = v26;
// label_10617d3ec:
          if v2 == 5 {
            v61 = 0xffffffffffffffff as *mut *mut u8;
            v62 = 0xffffffffffffffff as *mut *mut u8;
// label_10617d7b4:
            v63 = 0xffffffffffffffff as *mut *mut u8;
            /* kuna: unstructured goto to label_10617ce5c */ panic!("kuna: unstructured goto to label_10617ce5c");
          }
          if v74 == 0 {
            /* kuna: unstructured goto to label_10617d944 */ panic!("kuna: unstructured goto to label_10617d944");
          }
          v26 = (v9 as i64 + 1) as *mut i64;
          if *(v9 as *mut u8) != 0xc0 { // branch-flip
            v19[0] = 0;
            __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history5MapIdENtB6_9Versioned16decode_versionedRShEB15_(&mut v14,&mut v9,v19);
            __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history5MapIdENtB5_5ErrorEINtB5_7ContextB1a_B2m_E12with_contextNtNtB1f_6string6StringNCINvXs2i_NtB1L_18history_checkpointNtB3F_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB3F_23CheckpointHashingReaderEEs9_0EB1L_(&mut v8,&mut v14);
            if v8 == 0xffffffffffffffff as *mut *mut u8 {
              v22 = 1;
              v58 = 1;
              v4 = 1;
              v66 = v80;
              /* kuna: unstructured goto to label_10617d394 */ panic!("kuna: unstructured goto to label_10617d394");
            }
            v67 = v80;
            v43 = v81;
            v49 = v52;
            v59 = a6;
            v61 = v8;
          }
          else {
            v74 -= 1;
            v61 = 0xffffffffffffffff as *mut *mut u8;
            v9 = v26;
          }
          if v2 < 7 {
            v62 = 0xffffffffffffffff as *mut *mut u8;
            /* kuna: unstructured goto to label_10617d7b4 */ panic!("kuna: unstructured goto to label_10617d7b4");
          }
          if v74 != 0 { // branch-flip
            v26 = (v9 as i64 + 1) as *mut i64;
            if *(v9 as *mut u8) != 0xc0 { // branch-flip
              v20[0] = 0;
              __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint34HistoryCheckpointRegisterObjectRefENtB6_9Versioned16decode_versionedRShEB15_(&mut v14,&mut v9,v20);
              __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint34HistoryCheckpointRegisterObjectRefENtB5_5ErrorEINtB5_7ContextB1a_B32_E12with_contextNtNtB1f_6string6StringNCINvXs2i_B1J_NtB1J_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB1J_23CheckpointHashingReaderEEsb_0EB1L_(&mut v8,&mut v14);
              v70 = v80;
              if v8 == 0xffffffffffffffff as *mut *mut u8 {
                /* kuna: unstructured goto to label_10617d9e8 */ panic!("kuna: unstructured goto to label_10617d9e8");
              }
              v49 = v81;
              v59 = v25;
              v62 = v8;
            }
            else {
              v74 -= 1;
              v62 = 0xffffffffffffffff as *mut *mut u8;
              v9 = v26;
            }
            if v2 == 7 {
              /* kuna: unstructured goto to label_10617d7b4 */ panic!("kuna: unstructured goto to label_10617d7b4");
            }
            if v74 != 0 {
              v26 = (v9 as i64 + 1) as *mut i64;
              if *(v9 as *mut u8) != 0xc0 { // branch-flip
                v21[0] = 0;
                __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint29HistoryCheckpointMapObjectRefENtB6_9Versioned16decode_versionedRShEB15_(&mut v14,&mut v9,v21);
                __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint29HistoryCheckpointMapObjectRefENtB5_5ErrorEINtB5_7ContextB1a_B2X_E12with_contextNtNtB1f_6string6StringNCINvXs2i_B1J_NtB1J_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB1J_23CheckpointHashingReaderEEsd_0EB1L_(&mut v8,&mut v14);
                if v8 == 0xffffffffffffffff as *mut *mut u8 {
                  /* kuna: unstructured goto to label_10617d9b4 */ panic!("kuna: unstructured goto to label_10617d9b4");
                }
                a4 = v80;
                v59 = v81;
                v63 = v8;
              }
              else {
                v74 -= 1;
                v63 = 0xffffffffffffffff as *mut *mut u8;
                v9 = v26;
              }
              if 9 <= v2 { // branch-flip
                v54 = v2 - 8;
                loop {
                  v66 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(&mut v9) as *mut *const ();
                  if v66 != core::ptr::null_mut__ {
                    v5 = 1;
                    v4 = 1;
                    v58 = 1;
                    v22 = 1;
                    v55 = v66;
                    v69 = v29;
                    v68 = v77;
                    /* kuna: unstructured goto to label_10617d93c */ panic!("kuna: unstructured goto to label_10617d93c");
                  }
                  v54 -= 1;
                  if !(v54 != 0) {
                    break;
                  }
                }
              }
              else {
              }
              /* kuna: unstructured goto to label_10617ce5c */ panic!("kuna: unstructured goto to label_10617ce5c");
            }
            v80 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_unexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_value_,0x17) as *mut *const ();
// label_10617d9b4:
            if 1 <= (v62 as i64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,v62 as i64 * 0x38,8);
            }
          }
          else {
            v80 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_unexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_value_,0x17) as *mut *const ();
          }
// label_10617d9e8:
          v4 = 1;
          v22 = 1;
          v58 = 1;
          v66 = v80;
          v5 = 1;
          v6 = v4;
          v7 = 1;
          if v61 == 0xffffffffffffffff as *mut *mut u8 {
            /* kuna: unstructured goto to label_10617d394 */ panic!("kuna: unstructured goto to label_10617d394");
          }
          /* kuna: unstructured goto to label_10617d35c */ panic!("kuna: unstructured goto to label_10617d35c");
        }
        v16[0] = 0;
        __RINvXs9_CscrEF41KkH36_9versionedmNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&mut v14,&mut v9,v16);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultmNtB5_5ErrorEINtB5_7ContextmB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2i_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB2H_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB2H_23CheckpointHashingReaderEEs7_0EB2J_(&mut v8,&mut v14);
        if v8 as i32 != 1 {
          v67 = v34;
          v43 = v45;
          v49 = v51;
          v59 = a6;
          v38 = v8._4_4_;
          /* kuna: unstructured goto to label_10617d3ec */ panic!("kuna: unstructured goto to label_10617d3ec");
        }
        v4 = 1;
        v22 = 1;
        v58 = 1;
        v66 = v80;
      }
      else {
// label_10617d944:
        v66 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_unexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_value_,0x17) as *mut *const ();
        v4 = 1;
        v22 = 1;
        v58 = 1;
      }
      /* kuna: unstructured goto to label_10617d394 */ panic!("kuna: unstructured goto to label_10617d394");
    }
    v17 = _deltadb::history_checkpoint::HistoryCheckpointdeltadb::history::HistoryIddeltadb::history_checkpoint::CheckpointScratchBufferdeltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId_;
    v79 = 0x2e;
    v14 = &mut v17;
    v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v8,0x1094309e5,&mut v14);
    v82 = v77;
    v14 = 0xffffffffffffffff as *mut *mut u8;
    v80 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&mut v8,&mut v14) as *mut *const ();
    v10 = 0xffffffffffffffff as *mut *mut u8;
    v72 = 0xffffffffffffffff as *mut *mut u8;
    v78 = v77;
// label_10617d608:
    v22 = 1;
    v4 = 1;
    v27 = v10;
    v53 = v78;
    v66 = v80;
// label_10617d614:
    if v27 != 0xffffffffffffffff as *mut *mut u8 {
      if v53 != core::ptr::null_mut__ {
        v23 = v68;
        loop {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtBG_5delta7DeltaIdEEBG_(v23);
          v23 = &mut v23[0xe0];
          v53 = &mut v53[-1];
          if !(v53 != core::ptr::null_mut__) {
            break;
          }
        }
      }
      if v27 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v27 as i64 * 0xe0,8);
      }
    }
    v23 = v66;
    if v22 {
// label_10617d660:
      v23 = v66;
      if v72 != 0xffffffffffffffff as *mut *mut u8 {
        if v60 != core::ptr::null_mut__ {
          v23 = &mut v69[0x78];
          loop {
            (**((*(&mut v23[-0x38] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v23[-0x20] as *mut u64),*(&mut v23[-0x30] as *mut u64),*(&mut v23[-0x28] as *mut u64));
            (**((*(&mut v23[-0x18] as *mut i64) + 0x20) as *mut *mut *const ()))(*(v23 as *mut u64),*(&mut v23[-0x10] as *mut u64),*(&mut v23[-8] as *mut u64));
            v23 = &mut v23[0x80];
            v60 = &mut v60[-1];
            if !(v60 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        v23 = v66;
        if v72 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,(v72 as i64) << 7,8);
          v23 = v66;
        }
      }
    }
  }
  else {
    v58 = 1;
    v66 = __RNCINvXs2i_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEse_0Bb_() as *mut *const ();
    v4 = 0;
    v62 = 0xffffffffffffffff as *mut *mut u8;
    v61 = 0xffffffffffffffff as *mut *mut u8;
    v27 = 0xffffffffffffffff as *mut *mut u8;
    v72 = 0xffffffffffffffff as *mut *mut u8;
    v73 = 0xffffffffffffffff as *mut *mut u8;
    v25 = 0xffffffffffffffff as *mut *mut u8;
    v22 = 1;
// label_10617d300:
    if 1 <= (v62 as i64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,v62 as i64 * 0x38,8);
    }
    v5 = v22;
    v6 = v58;
    v7 = v4;
    if v61 != 0xffffffffffffffff as *mut *mut u8 {
// label_10617d35c:
      v4 = v7;
      v58 = v6;
      v22 = v5;
      if v61 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,(v61 as i64) << 5,8);
      }
    }
    if v25 != 0xffffffffffffffff as *mut *mut u8 { // branch-flip
// label_10617d394:
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointWorktreeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v18);
      if v25 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10617d3ac */ panic!("kuna: unstructured goto to label_10617d3ac");
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v25 as i64 * 0x198,8);
      if v58 {
        /* kuna: unstructured goto to label_10617d614 */ panic!("kuna: unstructured goto to label_10617d614");
      }
    }
    else {
// label_10617d3ac:
      if v58 {
        /* kuna: unstructured goto to label_10617d614 */ panic!("kuna: unstructured goto to label_10617d614");
      }
    }
    v23 = v66;
    if v22 {
      /* kuna: unstructured goto to label_10617d660 */ panic!("kuna: unstructured goto to label_10617d660");
    }
  }
  v72 = v23 as *mut *mut u8;
  if (v4 && (v73 != 0xffffffffffffffff as *mut *mut u8)) {
    if v56 != core::ptr::null_mut__ {
      v23 = &mut v71[0x58];
      loop {
        (**((*(&mut v23[-0x18] as *mut i64) + 0x20) as *mut *mut *const ()))(*(v23 as *mut u64),*(&mut v23[-0x10] as *mut u64),*(&mut v23[-8] as *mut u64));
        v23 = &mut v23[0x60];
        v56 = &mut v56[-1];
        if !(v56 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    if v73 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,v73 as i64 * 0x60,8);
    }
  }
// label_10617d704:
  v8 = 0x109216427 as *mut *mut u8;
  v80 = 0x2b as *mut *const ();
  v14 = 0xffffffffffffffff as *mut *mut u8;
  v81 = v72;
  v23 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(&mut v8,&mut v14) as *mut *const ();
  (*a0).field_0x0 = 0xffffffffffffffff as *mut *mut u8;
  (*a0).field_0x8 = v23;
  return;
}
