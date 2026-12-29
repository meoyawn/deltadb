// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::settings_access::apply_settings_edit
// Address: 0x10339a8b4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools15settings_access19apply_settings_edit(mut a0: *mut struct_129, mut a1: *mut u64, mut a2: *mut struct_75) // ite-dedupe
{
  let mut v1: u32; // w11
  let mut v2: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x1c8
  let mut v3: u64; // x1 | x21
  let mut v4: *mut u8; // x0
  let mut v5: i64; // x19
  let mut v6: [u8; 16]; // q0 | stack - 0x11f | stack - 0x120 | stack - 0x127 | stack - 0x128 | stack - 0x1e8
  let mut v7: [u8; 16]; // q0 | stack - 0x10f | stack - 0x110 | stack - 0x117 | stack - 0x118 | stack - 0x170
  let mut v8: [u8; 16]; // q0 | stack - 0x100 | stack - 0x107 | stack - 0x108 | stack - 0x1d0 | stack - 0xb8 | x1:x0
  let mut v9: [u8; 16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xa8 | stack - 0xe7 | stack - 0xe8 | stack - 0xef | stack - 0xf0 | x1 | x24 | x8
  let mut v10: u8; // stack - 0xe0
  let mut v11: [u8; 7]; // stack - 0xdf
  let mut v12: u64; // d0 | stack - 0x140 | stack - 0xf0 | x0 | x1 | x10 | x22 | x8
  let mut v13: u8; // stack - 0x1d0 | w8
  let mut v14: u64; // d1 | stack - 0x1d8
  let mut v15: u8; // stack - 0xf0 | w8
  let mut v16: i64; // stack - 0xa8 | x8
  let mut v17: u64; // d0 | stack - 0x140 | stack - 0x180 | stack - 0x190 | x1 | x10 | x25 | x8
  let mut v18: [u8; 8]; // stack - 0x1f0
  let mut v19: *mut struct_130; // x0 | x23
  let mut v20: i64; // stack - 0x108 | x0 | x8 | x9
  let mut v21: *mut (); // stack - 0x188 | stack - 0x88 | x0 | x25 | x26
  let mut v22: *mut (); // stack - 0x188 | x0 | x23 | x26 | x9
  let mut v23: u64; // x1
  let mut v24: u8; // w8
  let mut v25: u8; // w25 | w8
  let mut v26: u64; // stack - 0x140 | stack - 0x190 | stack - 0x90 | x1 | x22 | x24 | x8
  let mut v27: *mut u8; // x8
  let mut v28: *mut u8; // x0 | x8
  let mut v29: *mut u64; // x8
  let mut v30: u64; // x8
  let mut v31: u64; // x0 | x1 | x10 | x25 | x8 | x9
  let mut v32: u64; // stack - 0x140 | stack - 0x180 | stack - 0x190 | x22 | x25 | x8 | x9
  let mut v33: *mut u64; // x0 | x21
  let mut v34: u64; // stack - 0x80 | x22 | x23 | x8 | x9
  let mut v35: u64; // stack - 0x180 | x0 | x25 | x8
  let mut v36: *mut (); // stack - 0x1f8 | x0 | x26
  let mut v37: [u8; 7]; // stack - 0x1cf
  let mut v38: u64; // stack - 0x1c8
  let mut v39: u64; // stack - 0x1c0
  let mut v40: u64; // d0 | stack - 0x1b8
  let mut v41: u64; // q0 | stack - 0x1b0
  let mut v42: u64; // d1 | stack - 0x1a8
  let mut v43: u64; // q1 | stack - 0x1a0
  let mut v44: u64; // stack - 0x198 | x8
  let mut v45: *mut (); // q0 | stack - 0x188 | x0 | x1 | x26 | x9
  let mut v46: u64; // d1 | stack - 0x180 | x2 | x25 | x8
  let mut v47: u64; // q1 | stack - 0x178
  let mut v48: u64; // d1 | stack - 0x160
  let mut v49: u64; // q1 | stack - 0x100 | stack - 0x158
  let mut v50: u64; // stack - 0x150 | stack - 0xf8 | x8
  let mut v51: u8; // stack - 0x138 | w9
  let mut v52: [u8; 7]; // stack - 0x137
  let mut v53: u8; // stack - 0x130 | w8
  let mut v54: [u8; 7]; // stack - 0x12f
  let mut v55: u8; // stack - 0x128
  let mut v56: [u8; 7]; // stack - 0x127
  let mut v57: u8; // stack - 0x120
  let mut v58: [u8; 7]; // stack - 0x11f
  let mut v59: u8; // stack - 0x118
  let mut v60: [u8; 7]; // stack - 0x117
  let mut v61: u8; // stack - 0x110
  let mut v62: [u8; 7]; // stack - 0x10f
  let mut v63: u8; // stack - 0x108
  let mut v64: [u8; 7]; // stack - 0x107
  let mut v65: u64; // q1 | stack - 0x100 | x1 | x8 | x9
  let mut v66: u64; // stack - 0xf8 | x8
  let mut v67: [u8; 7]; // stack - 0xef
  let mut v68: u8; // stack - 0x138 | stack - 0xe8 | w9
  let mut v69: [u8; 7]; // stack - 0x137 | stack - 0xe7
  let mut v70: u8; // stack - 0x130 | stack - 0xe0
  let mut v71: [u8; 7]; // stack - 0x12f | stack - 0xdf
  let mut v72: u8; // stack - 0x128 | stack - 0xd8
  let mut v73: u64; // d0 | stack - 0xd7
  let mut v74: u64; // q0 | stack - 0xcf
  let mut v75: u64; // d0 | stack - 0xc7
  let mut v76: [u8; 7]; // stack - 0x10f | stack - 0xbf
  let mut v77: u8; // stack - 0x108 | stack - 0xb8
  let mut v78: [u8; 15]; // stack - 0xb7
  let mut v79: u64; // stack - 0xa0
  let mut v80: u64; // stack - 0x98 | x8
  let mut v81: u64; // stack - 0x80 | stack - 0x98 | x8
  
  v34 = (*a2).field_0x0;
  v26 = v34 ^ 0x8000000000000000;
  if 0 <= (v34 as i64) {
    v26 = 4;
  }
  if v26 & 0xfffffffffffffffe != 2 {
    *(&mut (*a0).field_0x8 as *mut u8) = 0;
// label_10339a928:
    (*a0).field_0x0 = 0xffffffffffffffff;
    return;
  }
  __RNvNtCsdoEQe1Fic8n_7jsonptr7pointer8validate(&mut v12,(*a2).field_0x10,(*a2).field_0x18);
  if v53 != 0xff {
    *(&mut (*a0).field_0x8 as *mut u8) = 1;
    /* kuna: unstructured goto to label_10339a928 */ panic!("kuna: unstructured goto to label_10339a928");
  }
  __RNvMs0_NtCsdoEQe1Fic8n_7jsonptr7pointerNtB5_7Pointer10split_back(&mut v12,v12,CONCAT71(v52,v51));
  v32 = v12;
  v5 = CONCAT71(v54,v53);
  if v5 == -2 {
    *(&mut (*a0).field_0x8 as *mut u8) = 3;
    /* kuna: unstructured goto to label_10339a928 */ panic!("kuna: unstructured goto to label_10339a928");
  }
  v35 = 0x8000000000000002;
  v3 = CONCAT71(v52,v51);
  v6._1_7_ = v56;
  v6[0] = v55;
  v6[8] = v57;
  v6._9_7_ = v58;
  v31 = *a1 ^ 0x8000000000000000;
  if 0 <= (*a1 as i64) {
    v31 = 5;
  }
  if 3 <= (v31 as i64) { // branch-flip
    if v31 != 3 { // branch-flip
      if v31 != 4 { // branch-flip
        __RNvXNtCsdUSM20XaA0S_8indexmap3mapINtB2_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(&mut v14,a1);
      }
      else {
        __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(&mut v13,&mut a1[1]);
        v14 = 0x8000000000000004;
      }
    }
    else {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v13,&mut a1[1]);
      v14 = 0x8000000000000003;
    }
  }
  else if v31 != 0 { // branch-flip
    if v31 != 1 { // branch-flip
      v8._0_16_ = *(&mut a1[1] as *mut [u8; 16]);
      v38 = SUB168(v8._0_16_,8);
      v37 = SUB167(v8._0_16_,1);
      v13 = SUB161(v8._0_16_,0);
      v14 = 0x8000000000000002;
    }
    else {
      v13 = *(&mut a1[1] as *mut u8);
      v14 = 0x8000000000000001;
    }
  }
  else {
    v14 = 0x8000000000000000;
  }
  if v34 != 0x8000000000000002 { // branch-flip
    __RNvXs_NtNtCsdoEQe1Fic8n_7jsonptr7resolve4jsonNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB6_10ResolveMut11resolve_mut(&mut v12,&mut v14,v32,v3);
    if v12 == 0xffffffffffffffff {
      v33 = CONCAT71(v52,v51) as *mut u64;
      /* kuna: unstructured goto to label_10339ad58 */ panic!("kuna: unstructured goto to label_10339ad58");
    }
    if 1 <= (v12 as i64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v52,v51),v12,1);
    }
// label_10339aaa8:
    v25 = 4;
// label_10339ae88:
    *(&mut (*a0).field_0x8 as *mut u8) = v25;
// label_10339ae8c:
    (*a0).field_0x0 = 0xffffffffffffffff;
  }
  else {
    __RNvMs0_NtCsdoEQe1Fic8n_7jsonptr7pointerNtB5_7Pointer6tokens(&mut v15,v32,v3);
    __RNvXs4_NtCsdoEQe1Fic8n_7jsonptr5tokenNtB5_6TokensNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v16,&mut v15);
    if v16 != -2 { // branch-flip
      v19 = (*dat_1099fcff8)() as *mut struct_130;
      v33 = &mut v14;
      v34 = 10;
      loop {
        v9._8_8_ = v79;
        v9._0_8_ = v16;
        v81 = v80;
        v32 = *v33 ^ 0x8000000000000000;
        v25 = 5;
        if 0 <= (*v33 as i64) {
          v32 = 5;
        }
        if v32 != 5 {
          if v32 == 4 {
            __RNvMNtCsdoEQe1Fic8n_7jsonptr5tokenNtB2_5Token7decoded(&mut v12,v9);
            v4 = CONCAT71(v52,v51) as *mut u8;
            v20 = CONCAT71(v54,v53);
            if v20 != 1 { // branch-flip
              if v20 == 0 {
                /* kuna: unstructured goto to label_10339ae04 */ panic!("kuna: unstructured goto to label_10339ae04");
              }
              v24 = *v4;
              v35 = 0;
// label_10339abdc:
              v28 = v4;
              if v24 == 0x2b {
                v28 = &mut v4[1];
              }
              v32 = v20 - (v24 == 0x2b) as u64;
              if 0x11 <= v32 { // branch-flip
                while v32 != 0 {
                  if SUB168(ZEXT816(v35) * ZEXT816(10),8) != 0 {
                    /* kuna: unstructured goto to label_10339ae04 */ panic!("kuna: unstructured goto to label_10339ae04");
                  }
                  v31 = v35 * 10;
                  v27 = &mut v28[1];
                  v1 = *v28 as u32 - 0x30;
                  v35 = v31 + v1;
                  if (9 < v1 || (v32 = v32 - 1, v28 = v27, CARRY8(v31,v1 as u64))) {
                    /* kuna: unstructured goto to label_10339ae04 */ panic!("kuna: unstructured goto to label_10339ae04");
                  }
                }
              }
              else {
                while v32 != 0 {
                  v27 = &mut v28[1];
                  if 9 < *v28 as u32 - 0x30 {
                    /* kuna: unstructured goto to label_10339ae04 */ panic!("kuna: unstructured goto to label_10339ae04");
                  }
                  v35 = v35 * 10 + (*v28 as u32 - 0x30) as u64;
                  v32 -= 1;
                  v28 = v27;
                }
              }
              if 1 <= (v12 as i64) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v12,1);
              }
              if v35 < v33[3] {
                v33 = (v33[2] + v35 * 0x48) as *mut u64;
                /* kuna: unstructured goto to label_10339acdc */ panic!("kuna: unstructured goto to label_10339acdc");
              }
            }
            else {
              v24 = *v4;
              if (v24 != 0x2b && (v24 != 0x2d)) {
                /* kuna: unstructured goto to label_10339ac48 */ panic!("kuna: unstructured goto to label_10339ac48");
              }
// label_10339ae04:
              if 1 <= (v12 as i64) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v12,1);
              }
            }
            v25 = 4;
          }
          if v9._0_8_ != -1 && v9._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._8_8_,v9._0_8_,1);
          }
          *(&mut (*a0).field_0x8 as *mut u8) = v25;
          /* kuna: unstructured goto to label_10339ae8c */ panic!("kuna: unstructured goto to label_10339ae8c");
        }
        __RNvMNtCsdoEQe1Fic8n_7jsonptr5tokenNtB2_5Token7decoded(&mut v12,v9);
        v22 = CONCAT71(v52,v51) as *mut ();
        v35 = CONCAT71(v54,v53);
        v32 = v12;
        v21 = v22;
        if v12 == 0xffffffffffffffff {
          if v54 < 0 {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v36);
            /* kuna: unstructured goto to label_10339af3c */ panic!("kuna: unstructured goto to label_10339af3c");
          }
          if v35 != 0 { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v35,1) as *mut ();
            if v21 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v35); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            memcpy(v21,v22,v35);
            v36 = v21;
            v32 = v35;
          }
          else {
            v32 = 0;
            v21 = 0x1 as *mut ();
            v36 = 0x1 as *mut ();
          }
        }
        v17 = v32;
        v45 = v21;
        v46 = v35;
        __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE5entryCsjRfj4QlNGuc_5tools(&mut v12,v33,&mut v17);
        v22 = CONCAT71(v52,v51) as *mut ();
        v32 = CONCAT71(v54,v53);
        if v12 != 0xffffffffffffffff { // branch-flip
          v31 = CONCAT71(v56,v55);
          v3 = CONCAT71(v58,v57);
          v17 = v12;
          v45 = v22;
          v46 = v32;
          if (*v19).field_0x10 != 0x1 { // branch-flip
            v8._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys(v31,v3);
            v65 = SUB168(v8._0_16_,8);
            v20 = SUB168(v8._0_16_,0);
            (*v19).field_0x8 = v65;
            (*v19).field_0x10 = 1;
            v35 = v31;
          }
          else {
            v20 = (*v19).field_0x0;
            v65 = (*v19).field_0x8;
          }
          (*v19).field_0x0 = v20 + 1;
          v12 = 0;
          v52 = 0;
          v51 = 8;
          v58 = SUB167(dat_10969cce8,9);
          v57 = SUB161(dat_10969cce8,8);
          v56 = SUB167(dat_10969cce8,1);
          v55 = SUB161(dat_10969cce8,0);
          v62 = SUB167(dat_10969ccf8,9);
          v61 = SUB161(dat_10969ccf8,8);
          v60 = SUB167(dat_10969ccf8,1);
          v59 = SUB161(dat_10969ccf8,0);
          v54 = 0;
          v53 = b'\0';
          v64 = ((v20 as u64) >> 8) as [u8; 7];
          v63 = v20 as u8;
          v20 = __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE13insert_uniqueCsjRfj4QlNGuc_5tools(v31,v3,&mut v17,&mut v12);
        }
        else {
          v31 = *((v22 as i64 + 0x10) as *mut u64);
          if v31 <= v32 {
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v32,v31,0x10969cd08); // return-dupe
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v35);
          }
          v20 = *((v22 as i64 + 8) as *mut i64) + v32 * 0x68;
        }
        v33 = (v20 + 0x18) as *mut u64;
// label_10339acdc:
        if (v9._0_8_ != -1 && (v9._0_8_ != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._8_8_,v9._0_8_,1);
        }
        __RNvXs4_NtCsdoEQe1Fic8n_7jsonptr5tokenNtB5_6TokensNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v16,&mut v15);
        if !(v16 != -2) {
          break;
        }
      }
    }
    else {
      v33 = &mut v14;
    }
// label_10339ad58:
    v34 = *v33 ^ 0x8000000000000000;
    if 0 <= (*v33 as i64) {
      v34 = 5;
    }
    if v34 != 4 {
      if v34 == 5 {
        if v26 != 2 { // branch-flip
          if v26 != 3 {
            __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_codeopinternally_tagged_enum_DeltaSettingsRequestschemagetsetunsetimportfield_index_0____i___0field_index_0____i___1struct_variant_DeltaSettingsRequest::Get_with_1_elementvaluefield_index_0____i___2struct_variant_DeltaSettingsRequest::Set_with_2_elementsstruct_variant_DeltaSettingsRequest::Unset_with_1_elementfrom_filekeyfield_index_0____i___5struct_variant_DeltaSettingsRequest::Import_with_5_elementsMapAccess::next_value_called_before_next_key_,0x28,0x10969b518);
            /* kuna: unstructured goto to label_10339b134 */ panic!("kuna: unstructured goto to label_10339b134");
          }
          __RNvMNtCsdoEQe1Fic8n_7jsonptr5tokenNtB2_5Token7decoded(&mut v17,v18);
          __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeeECsjRfj4QlNGuc_5tools(&mut v12,v33,v45,v46);
          if v12 == 0xffffffffffffffff {
            *(&mut (*a0).field_0x8 as *mut u8) = 4;
            (*a0).field_0x0 = 0xffffffffffffffff;
            if 1 <= (v17 as i64) {
              v22 = v45;
              v26 = v17;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v26,1); // crossjump-dupe
            }
            /* kuna: unstructured goto to label_10339ae94 */ panic!("kuna: unstructured goto to label_10339ae94");
          }
          v70 = v53;
          v69 = v52;
          v72 = v55;
          v71 = v54;
          v73 = CONCAT17(v57,v56);
          v74 = CONCAT17(v59,v58);
          v75 = CONCAT17(v61,v60);
          v76 = v62;
          v8._1_7_ = v64;
          v8[0] = v63;
          v8._8_8_ = v65;
          v78._0_15_ = SUB1615(v8._0_16_,1);
          v77 = v63;
          v67 = (v12 >> 8) as [u8; 7];
          v15 = v12 as u8;
          v68 = v51;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(&mut v15);
          if 1 <= (v17 as i64) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v17,1);
          }
        }
        else {
          __RNvMNtCsdoEQe1Fic8n_7jsonptr5tokenNtB2_5Token7decoded(&mut v15,v18);
          v11 = v71;
          v10 = v70;
          if CONCAT71(v67,v15) != -1 { // branch-flip
            v9._1_7_ = v67;
            v9[0] = v15;
            v9[8] = v68;
            v9._9_7_ = v69;
          }
          else {
            v22 = CONCAT71(v69,v68) as *mut ();
            v34 = CONCAT71(v71,v70);
            __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCsjRfj4QlNGuc_5tools(&mut v12,v34,0,1,1);
            v26 = CONCAT71(v52,v51);
            if v12 == 1 {
              /* kuna: unstructured goto to label_10339b14c */ panic!("kuna: unstructured goto to label_10339b14c");
            }
            v21 = CONCAT71(v54,v53) as *mut ();
            if v34 != 0 {
              memcpy(v21,v22,v34);
            }
            v9._8_8_ = v21 as u64;
            v9._0_8_ = v26;
          }
          v81 = CONCAT71(v11,v10);
          __RNvXs3_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,&mut a2[1]);
          __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsjRfj4QlNGuc_5tools(&mut v12,v33,v9,&mut v15);
          v17 = CONCAT71(v52,v51);
          v45 = CONCAT71(v54,v53) as *mut ();
          v46 = CONCAT71(v56,v55);
          v47 = CONCAT71(v58,v57);
          v7._1_7_ = v60;
          v7[0] = v59;
          v7[8] = v61;
          v7._9_7_ = v62;
          v48 = CONCAT71(v64,v63);
          v49 = v65;
          v50 = v66;
          if v17 != 0xffffffffffffffff {
            v33 = &mut v17;
// label_10339b044:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(v33);
          }
        }
        /* kuna: unstructured goto to label_10339b048 */ panic!("kuna: unstructured goto to label_10339b048");
      }
      v25 = 5;
      /* kuna: unstructured goto to label_10339ae88 */ panic!("kuna: unstructured goto to label_10339ae88");
    }
    __RNvMNtCsdoEQe1Fic8n_7jsonptr5tokenNtB2_5Token7decoded(&mut v12,v18);
    v22 = CONCAT71(v52,v51) as *mut ();
    __RNvMsv_NtCs8Mbv00yxnRz_4core3numj16from_ascii_radix(&mut v15,v22,CONCAT71(v54,v53));
    if v15 & 1 == 0 {
      v34 = CONCAT71(v69,v68);
      if 1 <= (v12 as i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v12,1);
      }
      if v26 == 2 {
// label_10339af3c:
        if v34 != v33[3] { // branch-flip
          __RNvXs3_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut a2[1]);
          if v33[3] <= v34 {
            *(&mut (*a0).field_0x8 as *mut u8) = 4;
            (*a0).field_0x0 = 0xffffffffffffffff;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(&mut v12);
            /* kuna: unstructured goto to label_10339ae94 */ panic!("kuna: unstructured goto to label_10339ae94");
          }
          v33 = (v33[2] + v34 * 0x48) as *mut u64;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(v33);
          v33[2] = CONCAT71(v54,v53);
          v33[3] = CONCAT71(v56,v55);
          v33[4] = CONCAT71(v58,v57);
          v33[5] = CONCAT71(v60,v59);
          v33[6] = CONCAT71(v62,v61);
          v33[7] = CONCAT71(v64,v63);
          v33[8] = v65;
          *v33 = v12;
          v33[1] = CONCAT71(v52,v51);
        }
        else {
          __RNvXs3_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut a2[1]);
          v26 = v33[3];
          if v26 == v33[1] {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsiplOEWqr4uH_10serde_json5value5ValueE8grow_oneBQ_(&mut v33[1]);
          }
          v29 = (v33[2] + v26 * 0x48) as *mut u64;
          v29[2] = CONCAT71(v54,v53);
          v29[3] = CONCAT71(v56,v55);
          v29[4] = CONCAT71(v58,v57);
          v29[5] = CONCAT71(v60,v59);
          v29[6] = CONCAT71(v62,v61);
          v29[7] = CONCAT71(v64,v63);
          v29[8] = v65;
          *v29 = v12;
          v29[1] = CONCAT71(v52,v51);
          v33[3] = v26 + 1;
        }
// label_10339b048:
        (*a0).field_0x20 = v40;
        (*a0).field_0x28 = v41;
        (*a0).field_0x30 = v42;
        (*a0).field_0x38 = v43;
        (*a0).field_0x40 = v44;
        v2._8_8_ = v39;
        v2._0_8_ = v38;
        (*a0).field_0x0 = v14;
        (*a0).field_0x8 = CONCAT71(v37,v13);
        *&mut (*a0).field_0x10 = v2._0_16_;
        if v5 < 1 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6._0_8_,v5,1); // return-dupe
        return;
      }
      if v26 != 3 {
// label_10339b134:
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_codeopinternally_tagged_enum_DeltaSettingsRequestschemagetsetunsetimportfield_index_0____i___0field_index_0____i___1struct_variant_DeltaSettingsRequest::Get_with_1_elementvaluefield_index_0____i___2struct_variant_DeltaSettingsRequest::Set_with_2_elementsstruct_variant_DeltaSettingsRequest::Unset_with_1_elementfrom_filekeyfield_index_0____i___5struct_variant_DeltaSettingsRequest::Import_with_5_elementsMapAccess::next_value_called_before_next_key_,0x28,0x10969b500);
// label_10339b14c:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v26,CONCAT71(v54,v53));
        v31 = v23;
        v32 = v30;
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v32,v31,0x10969cd08);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v35);
      }
      if v34 < v33[3] {
        __RNvMs_NtCshxvaOLs88l5_5alloc3vecINtB4_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueE6removeCsjRfj4QlNGuc_5tools(&mut v12,&mut v33[1],v34,0x10969b4e8);
        v33 = &mut v12;
        /* kuna: unstructured goto to label_10339b044 */ panic!("kuna: unstructured goto to label_10339b044");
      }
      /* kuna: unstructured goto to label_10339aaa8 */ panic!("kuna: unstructured goto to label_10339aaa8");
    }
    *(&mut (*a0).field_0x8 as *mut u8) = 4;
    (*a0).field_0x0 = 0xffffffffffffffff;
    if 1 <= (v12 as i64) {
      v26 = v12;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v26,1);
    }
  }
// label_10339ae94:
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(&mut v14);
  if v5 == -1 {
    return;
  }
  if v5 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6._0_8_,v5,1);
  return;
}
