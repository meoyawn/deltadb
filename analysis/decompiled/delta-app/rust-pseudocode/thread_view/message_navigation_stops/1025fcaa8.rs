// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::message_navigation_stops
// Address: 0x1025fcaa8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view24message_navigation_stops(mut a0: *mut [u8; 16], mut a1: u64, mut a2: i32) // return-dupe
{
  let mut v1: u64; // stack - 0x138 | stack - 0x3728 | stack - 0x3750 | stack - 0x3760 | stack - 0x3768 | stack - 0x9c60 | stack - 0x9c70 | x1 | x21 | x22 | x25 | x3 | x8 | x9
  let mut v2: i64; // x9
  let mut v3: [u8; 16]; // q0 | stack - 0x3770 | stack - 0x3778 | stack - 0x9c48 | x0 | x19 | x27 | x8
  let mut v4: u32; // w0 | w26
  let mut v5: i64; // stack - 0x108 | x0 | x25
  let mut v6: [u8; 3040]; // stack - 0x9c40
  let mut v7: i64; // stack - 0x9c58 | x8
  let mut v8: u64; // stack - 0x3758 | x0 | x24
  let mut v9: i64; // q1 | stack - 0x108 | stack - 0x36f8 | x0 | x25
  let mut v10: i64; // d1 | stack - 0x120 | stack - 0x3710 | x2 | x21
  let mut v11: u64; // stack - 0x3778 | stack - 0x9c48 | x19 | x27 | x8
  let mut v12: u64; // stack - 0x3750 | x25
  let mut v13: u64; // stack - 0x3750 | stack - 0x3760 | stack - 0x3768 | stack - 0x9c60 | stack - 0x9c70 | x1 | x21 | x22 | x25 | x3 | x8 | x9
  let mut v14: [u8; 16]; // q1 | stack - 0x150 | stack - 0x3738 | stack - 0x3740 | x1 | x8 | x9
  let mut v15: u32; // w0 | w26
  let mut v16: u64; // stack - 0x118 | stack - 0x36f0 | stack - 0x3708 | x0 | x26 | x8
  let mut v17: i64; // stack - 0x108 | stack - 0x110 | stack - 0xf0 | x0 | x24 | x25
  let mut v18: *mut i64; // stack - 0x9c78 | stack - 0x9c98 | x23 | x8 | x9
  let mut v19: *mut i64; // x9
  let mut v20: *mut i64; // x9
  let mut v21: *mut u64; // x20
  let mut v22: u64; // stack - 0x128 | stack - 0x3750 | stack - 0x3760 | stack - 0x3768 | stack - 0x9c70 | x1 | x21 | x22 | x23 | x25 | x3 | x8
  let mut v23: u32; // w22 | w8
  let mut v24: u64; // stack - 0x3760 | stack - 0x9c70 | x1 | x21 | x22 | x3
  let mut v25: i64; // stack - 0x110 | stack - 0x120 | stack - 0x36f8 | stack - 0x3710 | stack - 0xf8 | x10 | x2 | x21 | x22 | x24 | x8 | x9
  let mut v26: u64; // stack - 0x3758 | x0 | x24
  let mut v27: u64; // stack - 0x9c48 | x19 | x27
  let mut v28: u64; // stack - 0x3750 | stack - 0x3760 | stack - 0x3768 | stack - 0x9c60 | stack - 0x9c70 | x1 | x21 | x22 | x25 | x3 | x8 | x9
  let mut v29: i64; // stack - 0x9c50 | stack - 0x9c90 | x23
  let mut v30: u64; // stack - 0x9c48 | x19 | x27
  let mut v31: u64; // stack - 0x9060
  let mut v32: *mut u64; // stack - 0x6640 | stack - 0x9c88 | x10 | x8
  let mut v33: u8; // stack - 0x6638 | w8
  let mut v34: i64; // stack - 0x3770 | x0 | x8
  let mut v35: u64; // stack - 0x3768 | x21 | x8
  let mut v36: u64; // stack - 0x3748 | x2
  let mut v37: u64; // stack - 0x150 | stack - 0x3740 | x8 | x9
  let mut v38: u64; // stack - 0x3738
  let mut v39: u64; // stack - 0x3730
  let mut v40: u64; // stack - 0x138 | stack - 0x3728 | x12 | x8
  let mut v41: i64; // d0 | stack - 0x130 | stack - 0x3720 | x11 | x8
  let mut v42: u64; // q0 | stack - 0x128 | stack - 0x3718 | x1
  let mut v43: i64; // d1 | stack - 0x120 | stack - 0x3710 | x2
  let mut v44: u64; // q1 | stack - 0x118 | stack - 0x3708 | x0
  let mut v45: i64; // d1 | stack - 0x110 | stack - 0x3700
  let mut v46: i64; // q1 | stack - 0x108 | stack - 0x36f8 | x10
  let mut v47: u64; // d0 | stack - 0x100 | stack - 0x36f0 | x0 | x8
  let mut v48: i64; // q0 | stack - 0x36e8 | stack - 0xf8
  let mut v49: i64; // d0 | stack - 0x36e0 | stack - 0xf0
  let mut v50: u64; // q0 | stack - 0x36d8 | stack - 0xe8
  let mut v51: u64; // d1 | stack - 0x36d0 | stack - 0xe0
  let mut v52: u64; // q1 | stack - 0x36c8 | stack - 0xd8
  let mut v53: u64; // d1 | stack - 0x36c0 | stack - 0xd0
  let mut v54: u64; // q1 | stack - 0x36b8 | stack - 0xc8
  let mut v55: u64; // d0 | stack - 0x36b0 | stack - 0xc0
  let mut v56: u64; // q0 | stack - 0x36a8 | stack - 0xb8
  let mut v57: u64; // d0 | stack - 0x36a0 | stack - 0xb0
  let mut v58: u64; // q0 | stack - 0x3698 | stack - 0xa8
  let mut v59: u64; // d1 | stack - 0x3690 | stack - 0xa0
  let mut v60: u64; // q1 | stack - 0x3688 | stack - 0x98
  let mut v61: u64; // stack - 0x3680 | stack - 0x90 | x8
  let mut v62: [u8; 16]; // q0 | stack - 0x138 | stack - 0x140 | stack - 0x3728 | stack - 0x3730 | x8 | x9
  let mut v63: i64; // d0 | stack - 0x130 | stack - 0x3720 | x8
  let mut v64: u64; // q0 | stack - 0x128 | stack - 0x3718 | x1 | x23
  let mut v65: u64; // q1 | stack - 0x118 | stack - 0x3708 | x0 | x26
  let mut v66: i64; // d1 | stack - 0x110 | stack - 0x3700 | x24
  let mut v67: u64; // d0 | stack - 0x100 | stack - 0x36f0
  let mut v68: i64; // q0 | stack - 0x36e8 | stack - 0xf8 | x8
  let mut v69: i64; // d0 | stack - 0x36e0 | stack - 0xf0 | x0
  let mut v70: u64; // q0 | stack - 0x36d8 | stack - 0xe8
  let mut v71: u64; // d1 | stack - 0x36d0 | stack - 0xe0
  let mut v72: u64; // q1 | stack - 0x36c8 | stack - 0xd8
  let mut v73: u64; // d1 | stack - 0x36c0 | stack - 0xd0
  let mut v74: u64; // q1 | stack - 0x36b8 | stack - 0xc8
  let mut v75: u64; // d0 | stack - 0x36b0 | stack - 0xc0
  let mut v76: u64; // q0 | stack - 0x36a8 | stack - 0xb8
  let mut v77: u64; // d0 | stack - 0x36a0 | stack - 0xb0
  let mut v78: u64; // q0 | stack - 0x3698 | stack - 0xa8
  let mut v79: u64; // d1 | stack - 0x3690 | stack - 0xa0
  let mut v80: u64; // q1 | stack - 0x3688 | stack - 0x98
  let mut v81: u64; // stack - 0x3680 | stack - 0x90 | x8
  
  v31 = 0;
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot24turns_starting_at_offset(v6,a1,0);
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTNtCsd3o7nXBhynO_6thread4RoleINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEEEINtB2_18SpecFromIterNestedB11_INtNtNtNtB1B_4iter8adapters3map3MapINtNtNtB2P_7sources7from_fn6FromFnNCNvMs8_NtB14_16transcript_indexNtB3X_14ThreadSnapshot24turns_starting_at_offset0ENCNvCs8IpwkmZUuEM_11thread_view24message_navigation_stops0EE9from_iterB5d_(&mut v7,v6);
  if v30 != 0 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v30 << 3,8);
    if v34 == 0 {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v30 << 3); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v27 = 0;
    v11 = v30;
    v35 = 0;
    loop {
      v22 = v35;
      v18 = (v29 + v27 * 0x38) as *mut i64;
      if *v18 != 0 { // branch-flip
        if *v18 == 2 {
          /* kuna: unstructured goto to label_1025fcb90 */ panic!("kuna: unstructured goto to label_1025fcb90");
        }
        if v27 < v30 {
          v19 = (v29 + v27 * 0x38) as *mut i64;
          loop {
            v20 = &mut v19[7];
            if *v19 != 1 {
              /* kuna: unstructured goto to label_1025fcbd8 */ panic!("kuna: unstructured goto to label_1025fcbd8");
            }
            v27 += 1;
            v19 = v20;
            if !(v30 != v27) {
              break;
            }
          }
          v27 = v30;
        }
// label_1025fcbd8:
        v24 = v18[5];
        if v35 == v11 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecjE8grow_oneCs3pIKjI4cEDT_11apply_patch(&mut v11);
        }
        *((v34 + v22 * 8) as *mut u64) = v24;
        v35 = v22 + 1;
        if v30 <= v27 { // branch-flip
          v26 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1);
        }
        else {
          v26 = *((v29 + v27 * 0x38 + 0x28) as *mut u64);
        }
        if (a2 != 0 && (v27 == v30)) {
          break;
        }
        v13 = v24;
        v8 = v26;
        __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17items_from_offset(v6,a1,v24);
        v33 = 0;
        v32 = &mut v8;
        __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v12,v6);
        if v37 != 0xffffffffffffffff { // branch-flip
          if *v32 <= v12 { // branch-flip
            v23 = 0;
          }
          else {
            v23 = 0;
            loop {
              v1 = v12;
              v77 = v57;
              v78 = v58;
              v79 = v59;
              v80 = v60;
              v81 = v61;
              v69 = v49;
              v70 = v50;
              v71 = v51;
              v72 = v52;
              v73 = v53;
              v74 = v54;
              v75 = v55;
              v76 = v56;
              v63 = v41;
              v64 = v42;
              v10 = v43;
              v65 = v44;
              v66 = v45;
              v9 = v46;
              v67 = v47;
              v68 = v48;
              v14._8_8_ = v38;
              v14._0_8_ = v37;
              v62._8_8_ = v40;
              v62._0_8_ = v39;
              if 2 <= v37 { // branch-flip
                if v37 == 4 {
                  v15 = 0;
                  v4 = 0;
                  v1 = v40;
                  /* kuna: unstructured goto to label_1025fcdf4 */ panic!("kuna: unstructured goto to label_1025fcdf4");
                }
                v18 = &mut v10;
                if ((v37 == 3 || ((v37 == 2 && (v18 = &mut v9, v41 != 2)))) && (*v18 != 0)) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18[1],*v18 * 0x15,1);
                }
              }
              else {
                v15 = __RNvCs8IpwkmZUuEM_11thread_view27range_contains_visible_text(a1,v12,v36,v24,v26);
                v22 = v24;
                if v24 <= v1 {
                  v22 = v1;
                }
                v4 = v15;
                v1 = v62._8_8_;
// label_1025fcdf4:
                if 2 <= v1 {
                  (**((v63 + 0x20) as *mut *mut *const ()))(v65,v64,v10);
                  v15 = v4;
                }
                v1 = v22;
                if v15 == 0 {
                  v1 = v28;
                }
                v23 = v15 | v23;
                v28 = v1;
              }
              __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v12,v6);
              if v37 == 0xffffffffffffffff {
                /* kuna: unstructured goto to label_1025fced0 */ panic!("kuna: unstructured goto to label_1025fced0");
              }
              if !(v12 < *v32) {
                break;
              }
            }
          }
          v33 = 1;
          v25 = 2;
          if 2 <= v37 {
            v25 = v37 - 2;
          }
          if v25 != 2 { // branch-flip
            if v25 != 1 { // branch-flip
              if ((v25 == 0 && (v41 != 2)) && (v46 != 0)) {
                v16 = v47;
                v25 = v46;
// label_1025fceb4:
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v25 * 0x15,1);
              }
            }
            else {
              v16 = v44;
              v25 = v43;
              if v43 != 0 {
                /* kuna: unstructured goto to label_1025fceb4 */ panic!("kuna: unstructured goto to label_1025fceb4");
              }
            }
          }
          else if 2 <= v40 {
            (**((v41 + 0x20) as *mut *mut *const ()))(v44,v42);
          }
// label_1025fced0:
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(v6);
          if (v23 & 1 != 0 && (v24 < v28)) {
            v13 = v28;
            __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17items_from_offset(&mut v12,a1,v24);
            memcpy(v6,&mut v12,0x3600);
            v23 = 0;
            v32 = &mut v13;
            v33 = 0;
            loop {
              __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v14,v6);
              if v62._0_8_ == 0xffffffffffffffff {
                break;
              }
              v5 = v9;
              v17 = v66;
              v16 = v65;
              v25 = v10;
              v22 = v64;
              if *v32 <= (v14._0_8_ as u64) {
                v33 = 1;
                v25 = 2;
                if 2 <= (v62._0_8_ as u64) {
                  v25 = v62._0_8_ - 2;
                }
                if v25 == 2 {
                  if 2 <= v64 {
                    (**((v10 + 0x20) as *mut *mut *const ()))(v9,v65,v66);
                  }
                  break;
                }
                if v25 != 1 { // branch-flip
                  if (v25 != 0 || (v10 == 2)) {
                    break;
                  }
                  v17 = v69;
                  v25 = v68;
                  if v68 == 0 {
                    break;
                  }
                }
                else {
                  if v66 == 0 {
                    break;
                  }
                  v17 = v9;
                  v25 = v66;
                }
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v25 * 0x15,1);
                break;
              }
              v2 = 2;
              if 2 <= (v62._0_8_ as u64) {
                v2 = v62._0_8_ - 2;
              }
              if 3 < v2 {
                if v2 != 4 {
                  if v2 == 5 {
                    /* kuna: unstructured goto to label_1025fcff0 */ panic!("kuna: unstructured goto to label_1025fcff0");
                  }
                  /* kuna: unstructured goto to label_1025fcff8 */ panic!("kuna: unstructured goto to label_1025fcff8");
                }
                v18 = *((v62._8_8_ + 0x30) as *mut *mut i64);
                if *((v62._8_8_ + 0x38) as *mut i64) != 9 { // branch-flip
                  if *((v62._8_8_ + 0x38) as *mut i64) == 0xb {
                    v23 = (*v18 == 0x61705f796c707061 && *((v18 as i64 + 3) as *mut i64) == 0x68637461705f796c) | v23;
                  }
                }
                else {
                  v23 = (*v18 == 0x6c69665f74696465 && *(&mut v18[1] as *mut u8) == b'e') | v23;
                }
                if v23 & 1 == 0 {
                  v23 = 0;
                  /* kuna: unstructured goto to label_1025fcf68 */ panic!("kuna: unstructured goto to label_1025fcf68");
                }
// label_1025fd0d0:
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(v6);
                v22 = v35;
                if v35 == v11 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecjE8grow_oneCs3pIKjI4cEDT_11apply_patch(&mut v11);
                }
                *((v34 + v22 * 8) as *mut u64) = v28;
                v35 = v22 + 1;
                /* kuna: unstructured goto to label_1025fcb94 */ panic!("kuna: unstructured goto to label_1025fcb94");
              }
              if v2 != 2 { // branch-flip
                if v2 == 3 {
// label_1025fcff0:
                  if v23 & 1 != 0 {
                    /* kuna: unstructured goto to label_1025fd0d0 */ panic!("kuna: unstructured goto to label_1025fd0d0");
                  }
                  v23 = 0;
                }
// label_1025fcff8:
                if v2 == 2 {
                  /* kuna: unstructured goto to label_1025fd038 */ panic!("kuna: unstructured goto to label_1025fd038");
                }
                if v2 != 1 { // branch-flip
                  if (v2 == 0 && (v10 != 2)) {
                    v17 = v69;
                    v25 = v68;
                    if v68 != 0 {
                      /* kuna: unstructured goto to label_1025fd0c0 */ panic!("kuna: unstructured goto to label_1025fd0c0");
                    }
                  }
                }
                else if v66 != 0 {
                  v17 = v9;
                  v25 = v66;
// label_1025fd0c0:
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v25 * 0x15,1);
                }
              }
              else {
                v15 = __RNvCs8IpwkmZUuEM_11thread_view27range_contains_visible_text(a1,v14._0_8_,v14._8_8_,v24,v13);
                v23 |= v15;
// label_1025fd038:
                if 2 <= v22 {
                  (**((v25 + 0x20) as *mut *mut *const ()))(v5,v16,v17);
                }
              }
// label_1025fcf68:
              if v33 & 1 != 0 {
                break;
              }
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(v6);
          }
        }
        else {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(v6);
        }
      }
      else {
        v25 = v18[5];
        if v35 == v11 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecjE8grow_oneCs3pIKjI4cEDT_11apply_patch(&mut v11);
        }
        *((v34 + v22 * 8) as *mut i64) = v25;
        v35 = v22 + 1;
// label_1025fcb90:
        v27 += 1;
      }
// label_1025fcb94:
      if !(v27 < v30) {
        break;
      }
    }
    v3._8_8_ = v34;
    v3._0_8_ = v11;
    *a0 = v3._0_16_;
    *(a0[1] as *mut u64) = v35;
    v21 = (v29 + 0x10) as *mut u64;
    v27 = v30;
    loop {
      if 2 <= (v21[-2] as u64) {
        (**((v21[-1] + 0x20) as *mut *mut *const ()))(v21[2],*v21,v21[1]);
      }
      v21 = &mut v21[7];
      v27 -= 1;
      if !(v27 != 0) {
        break;
      }
    }
  }
  else {
    v11 = 0;
    v34 = 8;
    *(a0[1] as *mut u64) = 0;
    *a0 = ZEXT816(8) << 0x40;
  }
  if v7 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v7 * 0x38,8);
    return;
  }
  return;
}
