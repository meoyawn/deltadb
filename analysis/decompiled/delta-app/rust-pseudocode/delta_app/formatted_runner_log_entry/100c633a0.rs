// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::formatted_runner_log_entry
// Address: 0x100c633a0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8hsSsqM5tuH_9delta_app26formatted_runner_log_entry(mut a0: *mut struct_27, mut a1: *mut u8, mut a2: i64) // return-dupe
{
  let mut v1: *mut u8; // tmp
  let mut v2: u8; // w4 | w6
  let mut v3: u32; // w12
  let mut v4: i64; // x26
  let mut v5: u32; // stack - 0x108 | stack - 0xe0 | w8
  let mut v6: *mut (); // stack - 0xd8 | x27
  let mut v7: u64; // stack - 0xd0
  let mut v8: u32; // stack - 0xe8 | w8
  let mut v9: i64; // d0 | stack - 0x100
  let mut v10: u8; // tmpzr | zr
  let mut v11: *mut u8; // stack - 0x70 | stack - 0xc8 | x0 | x1 | x11 | x14 | x16 | x17 | x2 | x28 | x3
  let mut v12: *mut u8; // x0 | x17 | x5
  let mut v13: i64; // x0 | x22
  let mut v14: *mut u8; // stack - 0x80 | stack - 0xa8 | stack - 0xc8 | x1 | x11 | x14 | x15 | x17 | x2 | x28 | x3 | x8 | x9
  let mut v15: *mut u8; // x13 | x3
  let mut v16: *mut u8; // x3
  let mut v17: i64; // stack - 0x110 | x16 | x4 | x8
  let mut v18: *mut u8; // x8
  let mut v19: u32; // w12 | w9
  let mut v20: *mut u8; // x10
  let mut v21: *mut u8; // stack - 0xa8 | stack - 0xc8 | x10 | x11 | x14 | x15 | x2 | x28 | x3 | x5
  let mut v22: *mut u8; // stack - 0x70 | stack - 0xc8 | x1 | x11 | x14 | x16 | x17 | x2 | x28 | x3
  let mut v23: *mut u8; // x21
  let mut v24: u64; // x1 | x24
  let mut v25: [u8; 16]; // x1:x0
  let mut v26: i64; // q0 | stack - 0xf8
  let mut v27: i64; // stack - 0xf0 | x8
  let mut v28: u32; // stack - 0xe4
  let mut v29: u32; // stack - 0x108 | stack - 0xe0 | w8
  let mut v30: u32; // stack - 0xdc
  let mut v31: *mut (); // stack - 0xd8 | x25 | x27
  let mut v32: *mut u8; // stack - 0x80 | stack - 0xa8 | stack - 0xb8 | stack - 0xc8 | x1 | x11 | x14 | x15 | x17 | x2 | x28 | x3 | x8 | x9
  let mut v33: *mut u8; // stack - 0xb0 | stack - 0xc0 | x20
  let mut v34: *mut u8; // stack - 0x80 | stack - 0xa8 | stack - 0xb8 | stack - 0xc8 | x1 | x11 | x14 | x15 | x17 | x2 | x28 | x3 | x8 | x9
  let mut v35: *mut u8; // stack - 0xb0 | stack - 0xc0 | x12 | x20
  let mut v36: *mut u8; // stack - 0xa8 | x2 | x8
  let mut v37: u64; // stack - 0xa0
  let mut v38: u16; // stack - 0x98
  let mut v39: [u8; 6]; // stack - 0x96
  let mut v40: i64; // stack - 0x88 | x0 | x8
  let mut v41: *mut u8; // stack - 0x80 | x1 | x2 | x28 | x9
  let mut v42: i64; // stack - 0x78 | x13
  let mut v43: *mut u8; // stack - 0x70 | x1
  
  if (a2 == 0 || (*a1 != b'[')) {
    /* kuna: unstructured goto to label_100c637b0 */ panic!("kuna: unstructured goto to label_100c637b0");
  }
  v23 = (a2 - 1) as *mut u8;
  a1 = &mut a1[1];
  __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(&mut v7,a1,v23,0x1078097e9,2);
  if v7 & 1 != 0 {
    v21 = CONCAT62(v39,v38) as *mut u8;
    v20 = &mut v43[-1];
    v14 = v36;
    if v21 != 0xffffffffffffffff as *mut u8 { // branch-flip
      v11 = &mut v36[v20 as i64];
      if v11 < v41 {
// label_100c63480:
        if (v35 as u64) >> ((v11[v40] as u8) as u64 & 0x3f) & 1 != 0 { // branch-flip
          v11 = v21;
          if v21 <= v32 {
            v11 = v32;
          }
          v12 = &mut v11[v14 as i64 - v32 as i64];
          loop {
            if v43 <= v11 {
              v11 = v32;
              /* kuna: unstructured goto to label_100c634d0 */ panic!("kuna: unstructured goto to label_100c634d0");
            }
            v15 = &mut v11[v42];
            v22 = &mut (&mut v14[v40])[v11 as i64];
            v11 = &mut v11[1];
            v12 = &mut v12[1];
            if !(*v15 == *v22) {
              break;
            }
          }
          v21 = core::ptr::null_mut__;
          v14 = v12;
        }
        else {
          v21 = core::ptr::null_mut__;
          v14 = &mut v14[v43 as i64];
        }
        /* kuna: unstructured goto to label_100c63470 */ panic!("kuna: unstructured goto to label_100c63470");
      }
    }
    else {
      v21 = &mut v36[v20 as i64];
      if v21 < v41 {
        v11 = v32;
        if v32 <= v43 {
          v11 = v43;
        }
        v12 = &mut v32[-1];
        if v12 < v43 {
// label_100c63558:
          if (v35 as u64) >> ((v21[v40] as u8) as u64 & 0x3f) & 1 != 0 { // branch-flip
            v13 = -(v36 as i64);
            v14 = &mut v32[v36 as i64];
            v17 = v11 as i64 - v32 as i64;
            v21 = &mut v32[v42];
            loop {
              if v17 == 0 {
                v21 = v32;
                /* kuna: unstructured goto to label_100c635a4 */ panic!("kuna: unstructured goto to label_100c635a4");
              }
              v12 = &mut v21[1];
              v2 = *v21;
              v15 = &mut v14[v40];
              v13 -= 1;
              v14 = &mut v14[1];
              v17 -= 1;
              v21 = v12;
              if !(v2 == *v15) {
                break;
              }
            }
            v36 = -v13 as *mut u8;
          }
          else {
            v36 = &mut v36[v43 as i64];
          }
          /* kuna: unstructured goto to label_100c6354c */ panic!("kuna: unstructured goto to label_100c6354c");
        }
        loop {
          if (v35 as u64) >> ((v21[v40] as u8) as u64 & 0x3f) & 1 != 0 { // branch-flip
            v15 = &mut v32[v42];
            v21 = v14;
            v22 = v11;
            loop {
              if v32 == v22 {
                if v32 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_100c63688 */ panic!("kuna: unstructured goto to label_100c63688");
                }
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12,v43,0x109547d30); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              v16 = &mut v15[1];
              v2 = *v15;
              v1 = &mut (&mut v32[v40])[v21 as i64];
              v21 = &mut v21[1];
              v22 = &mut v22[-1];
              v15 = v16;
              if !(v2 == *v1) {
                break;
              }
            }
          }
          else {
            v21 = &mut v14[v43 as i64];
          }
          v14 = v21;
          v21 = &mut v14[v20 as i64];
          if !(v21 < v41) {
            break;
          }
        }
      }
    }
    /* kuna: unstructured goto to label_100c637b0 */ panic!("kuna: unstructured goto to label_100c637b0");
  }
  if v34 as u64 & 0x10000 != 0 {
    /* kuna: unstructured goto to label_100c637b0 */ panic!("kuna: unstructured goto to label_100c637b0");
  }
  if v32 != core::ptr::null_mut__ { // branch-flip
    if v41 <= v32 { // branch-flip
      v10 = 0;
      if v32 == v41 {
        /* kuna: unstructured goto to label_100c635c8 */ panic!("kuna: unstructured goto to label_100c635c8");
      }
    }
    else {
      v10 = v32[v40] == 0xc0;
      if 0xc0 <= v32[v40] {
        /* kuna: unstructured goto to label_100c635c8 */ panic!("kuna: unstructured goto to label_100c635c8");
      }
    }
// label_100c636f4:
    loop {
      v25 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v40,v41,v32,v41,0x109553c50);
      v41 = SUB168(v25,8);
      v40 = SUB168(v25,0);
      v32 = v18;
// label_100c63704:
      if !(!(v10 as bool)) {
        break;
      }
    }
// label_100c63708:
    v34 = v41;
    v14 = v41;
    if v32 != v41 {
      v34 = v32;
      v14 = v32;
    }
  }
  else {
// label_100c635c8:
    v14 = v32;
    if v32 != v41 { // branch-flip
      v21 = &mut v32[v40];
      v19 = (*v21 as u8) as u32;
      if *v21 <= 0xff {
        if 0xe0 <= v19 { // branch-flip
          v3 = v21[2] as u8 & 0x3f | (v21[1] as u8 & 0x3f) << 6;
          if 0xf0 <= v19 { // branch-flip
            v19 = v21[3] as u8 & 0x3f | v3 << 6 | (v19 & 7) << 0x12;
          }
          else {
            v19 = v3 | (v19 & 0x1f) << 0xc;
          }
        }
        else {
          v19 = v21[1] as u8 & 0x3f | (v19 & 0x1f) << 6;
        }
      }
      v24 = v34 as u64 & 1;
      v34 = v32;
      if v24 == 0 {
        if 0x80 <= v19 { // branch-flip
          if 0x800 <= v19 { // branch-flip
            v17 = 3;
            if 0x10000 <= v19 {
              v17 = 4;
            }
          }
          else {
            v17 = 2;
          }
        }
        else {
          v17 = 1;
        }
        v32 = &mut v32[v17];
        if v32 != core::ptr::null_mut__ {
          v10 = v32 == v41;
          if v41 <= v32 {
            /* kuna: unstructured goto to label_100c63704 */ panic!("kuna: unstructured goto to label_100c63704");
          }
          v10 = v32[v40] == 0xc0;
          if v32[v40] <= 0xbf {
            /* kuna: unstructured goto to label_100c636f4 */ panic!("kuna: unstructured goto to label_100c636f4");
          }
        }
        /* kuna: unstructured goto to label_100c63708 */ panic!("kuna: unstructured goto to label_100c63708");
      }
    }
    else {
      v24 = v34 as u64 & 1;
      v34 = v32;
      if v24 == 0 {
        /* kuna: unstructured goto to label_100c637b0 */ panic!("kuna: unstructured goto to label_100c637b0");
      }
    }
  }
// label_100c63730:
  v36 = &mut a1[v34 as i64];
  v7 = 0;
  v37 = 0;
  v38 = 1;
  v32 = v34;
  v33 = a1;
  v35 = a1;
  v25 = __RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs8hsSsqM5tuH_9delta_app(&mut v7);
  if (SUB168(v25,0) != 0 && (__RNvMs9_NtCs77YXHQgQ0SS_6chrono8datetimeINtB5_8DateTimeNtNtNtB7_6offset5fixed11FixedOffsetE18parse_from_rfc3339(&mut v8,SUB168(v25,0),SUB168(v25,8)), v8 != 0)) {
    v5 = v29;
    v17 = CONCAT44(v28,v8);
    if (__RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs8hsSsqM5tuH_9delta_app(&mut v7) != 0 && (v13 = __RNvXs0_CsclKHzy5pq0g_3logNtB5_5LevelNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(), v13 != 0)) {
      v25 = __RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs8hsSsqM5tuH_9delta_app(&mut v7);
      v24 = SUB168(v25,8);
      if (SUB168(v25,0) != core::ptr::null_mut__ && (__RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs8hsSsqM5tuH_9delta_app(&mut v7) == 0)) {
        __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8hsSsqM5tuH_9delta_app(&mut v8,v24,0,1,1);
        v4 = CONCAT44(v30,v29);
        if CONCAT44(v28,v8) != 1 { // branch-flip
          v6 = v31;
          if v24 != 0 {
            memcpy(v31,SUB168(v25,0),v24);
          }
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v9,v6,v24);
          if v4 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v4,1);
          }
          __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8hsSsqM5tuH_9delta_app(&mut v8,v23 as i64 - v14 as i64,0,1,1);
          v24 = CONCAT44(v30,v29);
          if v8 & 1 == 0 {
            if v23 != v14 {
              memcpy(v31,&mut a1[v14 as i64],v23 as i64 - v14 as i64);
            }
            __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new((*a0).field_0x20,v31,v23 as i64 - v14 as i64);
            if v24 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v24,1);
            }
            (*a0).field_0x8 = v9;
            (*a0).field_0x10 = v26;
            (*a0).field_0x18 = v27;
            (*a0).field_0x38 = v17;
            (*a0).field_0x40 = v5;
            (*a0).field_0x0 = v13;
            return;
          }
        }
        else {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v4,v31);
        }
        v25 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v24,v31);
        v43 = SUB168(v25,8);
        v12 = SUB168(v25,0);
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12,v43,0x109547d30);
      }
    }
  }
// label_100c637b0:
  (*a0).field_0x0 = 0;
  return;
  while  {
    v14 = &mut v21[v42 + -1];
    v12 = &mut (&mut v36[v40 + -1])[v21 as i64];
    v21 = &mut v21[-1];
    *v14 == *v12
  } {
// label_100c635a4:
    v14 = v36;
    if v21 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100c63688 */ panic!("kuna: unstructured goto to label_100c63688");
    }
  }
  v36 = &mut v36[v34 as i64];
// label_100c6354c:
  v21 = &mut v36[v20 as i64];
  if v41 <= v21 {
    /* kuna: unstructured goto to label_100c637b0 */ panic!("kuna: unstructured goto to label_100c637b0");
  }
  /* kuna: unstructured goto to label_100c63558 */ panic!("kuna: unstructured goto to label_100c63558");
  loop {
    if v43 <= v12 {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12,v43,0x109547d30);
    }
    v11 = v12;
    if v12[v42] != (&mut v14[v40])[v12 as i64] {
      break;
    }
// label_100c634d0:
    v12 = &mut v11[-1];
    if v11 <= v21 {
      /* kuna: unstructured goto to label_100c63688 */ panic!("kuna: unstructured goto to label_100c63688");
    }
  }
  v14 = &mut v14[v34 as i64];
  v21 = &mut v43[-(v34 as i64)];
// label_100c63470:
  v11 = &mut v14[v20 as i64];
  if v41 <= v11 {
    /* kuna: unstructured goto to label_100c637b0 */ panic!("kuna: unstructured goto to label_100c637b0");
  }
  /* kuna: unstructured goto to label_100c63480 */ panic!("kuna: unstructured goto to label_100c63480");
// label_100c63688:
  v34 = v14;
  v14 = &mut v14[v43 as i64];
  /* kuna: unstructured goto to label_100c63730 */ panic!("kuna: unstructured goto to label_100c63730");
}
