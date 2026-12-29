// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::apply_settings_changes
// Address: 0x104a5d0e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings22apply_settings_changes(mut a0: *mut struct_74, mut a1: *mut i64, mut a2: *mut struct_75) // return-dupe x4
{
  let mut v1: i64; // x8
  let mut v2: [u8; 16]; // q0 | stack - 0x137 | stack - 0x138 | stack - 0x140 | stack - 0xb0 | x1:x0 | x8
  let mut v3: u8; // ram 0x109874ff9
  let mut v4: u8; // ram 0x109874ffa
  let mut v5: u8; // ram 0x109874ffb
  let mut v6: u8; // ram 0x109874ffc
  let mut v7: u8; // ram 0x109874ffd
  let mut v8: u8; // ram 0x109874ffe
  let mut v9: u8; // ram 0x109874fff
  let mut v10: i64; // d0 | d1 | stack - 0x140 | stack - 0xb0 | x8
  let mut v11: i64; // d0 | stack - 0x140 | stack - 0xb0 | x8
  let mut v12: [u8; 16]; // q0 | stack - 0x158
  let mut v13: [u8; 16]; // q0 | stack - 0x158 | stack - 0xf0
  let mut v14: [u8; 16]; // q0 | stack - 0x158 | stack - 0xd0
  let mut v15: *mut (); // x0
  let mut v16: *mut struct_12; // x0 | x22
  let mut v17: u64; // ram 0x109875000 | x0
  let mut v18: *mut (); // x1
  let mut v19: u64; // x22 | x8
  let mut v20: i64; // x0 | x21 | x23 | x24
  let mut v21: i64; // q1 | ram 0x109875010 | x21 | x23 | x24 | x28 | x8
  let mut v22: i64; // x1 | x22 | x26
  let mut v23: i64; // d1 | ram 0x109875008 | x23 | x27
  let mut v24: u64; // x0 | x1 | x2 | x28 | x8 | x9
  let mut v25: u8; // b0 | stack - 0x138
  let mut v26: u8; // h0
  let mut v27: [u8; 15]; // q0
  let mut v28: u8; // s0
  let mut v29: [u8; 14]; // q0
  let mut v30: u8; // s0
  let mut v31: [u8; 13]; // q0
  let mut v32: u8; // d0
  let mut v33: [u8; 12]; // q0
  let mut v34: u8; // d0
  let mut v35: [u8; 11]; // q0
  let mut v36: u8; // d0
  let mut v37: [u8; 10]; // q0
  let mut v38: u8; // d0
  let mut v39: [u8; 9]; // q0
  let mut v40: u64; // q0 | stack - 0x130
  let mut v41: u64; // stack - 0x148 | x8
  let mut v42: u8; // b0 | stack - 0x138 | w8
  let mut v43: [u8; 7]; // stack - 0x137
  let mut v44: i64; // d0 | d1 | q0 | stack - 0x130 | stack - 0xa0
  let mut v45: u64; // q0 | q1 | stack - 0x128 | stack - 0x98 | x8
  let mut v46: i64; // d0 | stack - 0x120 | stack - 0x90 | x8
  let mut v47: i64; // q0 | stack - 0x118 | stack - 0x88
  let mut v48: i64; // d1 | stack - 0x110 | stack - 0x80 | x8
  let mut v49: [u8; 16]; // q0 | q1 | stack - 0x108 | x8
  let mut v50: u64; // stack - 0x148 | stack - 0xe0 | x8
  let mut v51: u64; // stack - 0x148 | stack - 0xc0 | x8
  let mut v52: u64; // q0 | stack - 0x138 | stack - 0xa8
  let mut v53: i64; // d1 | stack - 0xa0
  let mut v54: [u8; 16]; // d0 | q0 | q1 | ram 0x109879d10 | stack - 0x120 | stack - 0x128 | stack - 0x90 | stack - 0x98 | x8
  let mut v55: [u8; 16]; // q0 | q1 | ram 0x109879d20 | stack - 0x88 | x8
  
  if __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a1,a2) & 1 != 0 {
    return;
  }
  v19 = (*a2).field_0x0;
  if (*a1 < 0 || ((v19 as i64) < 0)) {
    v24 = v19 ^ 0x8000000000000000;
    if 0 <= (v19 as i64) {
      v24 = 5;
    }
    if 3 <= (v24 as i64) { // branch-flip
      if v24 != 3 { // branch-flip
        if v24 != 4 { // branch-flip
          v54._0_16_ = dat_109879d10;
          v55._0_16_ = dat_109879d20;
          v11 = 0;
          v52 = 8;
          v53 = 0;
          __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCse8sEpx4w0MC_14delta_settings(&mut v11,a2);
          v10 = v11;
          v43 = ((v52 as u64) >> 8) as [u8; 7];
          v42 = v52 as u8;
          v44 = v53;
          v45 = v54._0_8_;
          v46 = v54._8_8_;
          v47 = v55._0_8_;
          v48 = v55._8_8_;
          v49._0_16_ = *(&mut a2[1].field_0x18 as *mut [u8; 16]);
        }
        else {
          __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(&mut v10 as u64 | 8,(*a2).field_0x10,(*a2).field_0x18);
          v10 = -0x7ffffffffffffffc;
        }
      }
      else {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v10 as u64 | 8,(*a2).field_0x8);
        v10 = -0x7ffffffffffffffd;
      }
    }
    else if v24 != 0 { // branch-flip
      if v24 != 1 { // branch-flip
        v25 = (*a2).field_0x8[0];
        v26 = (*a2).field_0x8[1];
        v28 = (*a2).field_0x8[2];
        v30 = (*a2).field_0x8[3];
        v32 = (*a2).field_0x8[4];
        v34 = (*a2).field_0x8[5];
        v36 = (*a2).field_0x8[6];
        v38 = (*a2).field_0x8[7];
        v40 = (*a2).field_0x10;
        v39 = CONCAT81(v40,v38);
        v37 = CONCAT91(v39,v36);
        v35 = CONCAT101(v37,v34);
        v33 = CONCAT111(v35,v32);
        v31 = CONCAT121(v33,v30);
        v29 = CONCAT131(v31,v28);
        v27 = CONCAT141(v29,v26);
        v43 = v27 as [u8; 7];
        v10 = -0x7ffffffffffffffe;
        v42 = v25;
        v44 = v40;
      }
      else {
        v42 = (*a2).field_0x8[0];
        v10 = -0x7fffffffffffffff;
      }
    }
    else {
      v10 = -0x8000000000000000;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(a0);
    (*a0).field_0x20 = v46;
    (*a0).field_0x28 = v47;
    (*a0).field_0x30 = v48;
    (*a0).field_0x38 = v49._0_8_;
    (*a0).field_0x40 = v49._8_8_;
    (*a0).field_0x0 = v10;
    (*a0).field_0x8 = CONCAT71(v43,v42);
    (*a0).field_0x10 = v44;
    *((*a0).field_0x18 as *mut u64) = v45;
    return;
  }
  if 0 <= (*a0).field_0x0 { // branch-flip
    v20 = a1[1];
    v19 = a1[2];
    if v19 == 0 {
      /* kuna: unstructured goto to label_104a5d2b8 */ panic!("kuna: unstructured goto to label_104a5d2b8");
    }
// label_104a5d144:
    v22 = v19 * 0x68;
    v24 = (*a2).field_0x10;
    if v24 == 0 {
      loop {
        __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeBO_ECse8sEpx4w0MC_14delta_settings(&mut v10,a0,v20);
        if v10 != -1 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v10);
        }
        v20 += 0x68;
        v22 -= 0x68;
        if !(v22 != 0) {
          break;
        }
      }
      return;
    }
    v23 = *((*a2).field_0x8 as *mut i64);
    if v24 == 1 {
      v21 = v20;
      loop {
        v24 = *((v21 + 0x10) as *mut u64);
        if ((v24 != *((v23 + 0x10) as *mut u64) || (v18 = *((v23 + 8) as *mut *mut ()), v15 = *((v21 + 8) as *mut *mut ()), memcmp(v15,v18,v24) != 0)) && (__RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeBO_ECse8sEpx4w0MC_14delta_settings(&mut v10,a0,v21), v10 != -1)) {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v10);
        }
        v21 += 0x68;
        v22 -= 0x68;
        if !(v22 != 0) {
          break;
        }
      }
      v22 = v23 + 0x68;
      /* kuna: unstructured goto to label_104a5d2d0 */ panic!("kuna: unstructured goto to label_104a5d2d0");
    }
    v21 = v20;
    loop {
      v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut a2[1].field_0x18,v21);
      if (__RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofBL_ECse8sEpx4w0MC_14delta_settings(a2,v17,v21) != 1 && (__RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeBO_ECse8sEpx4w0MC_14delta_settings(&mut v10,a0,v21), v10 != -1)) {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v10);
      }
      v21 += 0x68;
      v22 -= 0x68;
      if !(v22 != 0) {
        break;
      }
    }
  }
  else {
    v16 = (*dat_1099fcff8)() as *mut struct_12;
    if (*v16).field_0x10 != 0x1 { // branch-flip
      v2._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v22 = SUB168(v2._0_16_,8);
      v20 = SUB168(v2._0_16_,0);
      (*v16).field_0x8 = v22;
      (*v16).field_0x10 = 1;
    }
    else {
      v20 = (*v16).field_0x0;
      v22 = (*v16).field_0x8;
    }
    (*v16).field_0x0 = v20 + 1;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(a0);
    (*a0).field_0x0 = 0;
    (*a0).field_0x8 = 8;
    (*a0).field_0x10 = 0;
    v21 = dat_109875010;
    v23 = dat_109875008;
    v3 = dat_109874ff9;
    v4 = dat_109874ffa;
    v5 = dat_109874ffb;
    v6 = dat_109874ffc;
    v7 = dat_109874ffd;
    v8 = dat_109874ffe;
    v9 = dat_109874fff;
    v17 = dat_109875000;
    (*a0).field_0x18[0] = dat_109874ff8;
    (*a0).field_0x18[1] = v3;
    (*a0).field_0x18[2] = v4;
    (*a0).field_0x18[3] = v5;
    (*a0).field_0x18[4] = v6;
    (*a0).field_0x18[5] = v7;
    (*a0).field_0x18[6] = v8;
    (*a0).field_0x18[7] = v9;
    (*a0).field_0x20 = v17;
    (*a0).field_0x28 = v23;
    (*a0).field_0x30 = v21;
    (*a0).field_0x38 = v20;
    (*a0).field_0x40 = v22;
    v20 = a1[1];
    v19 = a1[2];
    if v19 != 0 {
      /* kuna: unstructured goto to label_104a5d144 */ panic!("kuna: unstructured goto to label_104a5d144");
    }
// label_104a5d2b8:
    v23 = *((*a2).field_0x8 as *mut i64);
    v24 = (*a2).field_0x10;
  }
  if v24 == 0 {
    return;
  }
  v22 = v23 + v24 * 0x68;
// label_104a5d2d0:
  v23 += 0x18;
  loop {
    if v19 != 0 { // branch-flip
      if v19 != 1 { // branch-flip
        v2._0_16_ = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofBL_ECse8sEpx4w0MC_14delta_settings(a1,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut a1[7],v23 + -0x18),v23 + -0x18);
        v24 = SUB168(v2._0_16_,8);
        if SUB168(v2._0_16_,0) & 1 == 0 {
          /* kuna: unstructured goto to label_104a5d3b4 */ panic!("kuna: unstructured goto to label_104a5d3b4");
        }
        if v19 <= v24 {
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v24,v19,0x109879708); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
      }
      else {
        v24 = *((v23 + -8) as *mut u64);
        if (v24 != *((v20 + 0x10) as *mut u64) || (v18 = *((v20 + 8) as *mut *mut ()), v15 = *((v23 + -0x10) as *mut *mut ()), memcmp(v15,v18,v24) != 0)) {
          /* kuna: unstructured goto to label_104a5d3b4 */ panic!("kuna: unstructured goto to label_104a5d3b4");
        }
        v24 = 0;
      }
      v1 = v20 + v24 * 0x68 + 0x18;
      v21 = 0x1086b3c20;
      if v1 != 0 {
        v21 = v1;
      }
      v24 = __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v21,v23);
    }
    else {
// label_104a5d3b4:
      v21 = 0x1086b3c20;
      v24 = __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(0x1086b3c20,v23);
    }
    if v24 & 1 == 0 {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,v23 + -0x18);
      v13._0_16_ = v12._0_16_;
      v50 = v41;
      v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut (*a0).field_0x38,v13);
      v14._0_16_ = v12._0_16_;
      v51 = v41;
      __RNvMNtNtCsdUSM20XaA0S_8indexmap5inner5entryINtNtNtB6_3map5entry5EntryNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3newCse8sEpx4w0MC_14delta_settings(&mut v10,a0,v17,v14);
      if v10 != -1 { // branch-flip
        v2[8] = v42;
        v2._0_8_ = v10;
        v2._9_7_ = v43;
        v52 = SUB168(v2._0_16_,8);
        v11 = v10;
        v54._8_8_ = v46;
      }
      else {
        v52 = CONCAT71(v43,v42);
        v11 = -1;
      }
      v54._0_8_ = v45;
      v10 = -0x8000000000000000;
      __RNvCse8sEpx4w0MC_14delta_settings22apply_settings_changes(__RNvMsd_NtCsiplOEWqr4uH_10serde_json3mapNtB5_5Entry9or_insert(&mut v11,&mut v10),v21,v23);
    }
    v21 = v23 + 0x50;
    v23 += 0x68;
    if v21 == v22 {
      return;
    }
  }
}
