// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::rejection_diagnostics_metadata
// Address: 0x1025ffd14; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view30rejection_diagnostics_metadata(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: i64; // x21 | x25
  let mut v2: [u8; 16]; // stack - 0x120
  let mut v3: u64; // stack - 0xc8 | x21 | x28
  let mut v4: u64; // stack - 0x208 | stack - 0xb8 | x8 | x9
  let mut v5: i64; // q1 | stack - 0x1a0 | x0
  let mut v6: u64; // stack - 0x148
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x130 | stack - 0x190 | stack - 0x1f0 | stack - 0xc8 | stack - 0xd0 | x0 | x19 | x21 | x28 | x8 | x9
  let mut v8: u64; // d1 | stack - 0x1d8
  let mut v9: [u8; 16]; // d0 | q0 | q1 | stack - 0x140 | stack - 0x148 | stack - 0x188 | stack - 0x190 | stack - 0xc8 | x19 | x8
  let mut v10: [u8; 16]; // q0 | q1 | ram 0x10774e700 | stack - 0x118 | stack - 0x128 | stack - 0x130 | stack - 0x190 | stack - 0x1f0 | stack - 0xd0 | w8 | x21 | x8
  let mut v11: [u8; 16]; // q0 | q1 | stack - 0x118 | stack - 0x120 | stack - 0x128 | stack - 0x178 | stack - 0xc0 | x0 | x21 | x22
  let mut v12: u64; // q1 | stack - 0x158 | stack - 0x98 | stack - 0xf8
  let mut v13: *mut struct_12; // x0 | x21
  let mut v14: *mut [u8; 16]; // stack - 0x140 | x0
  let mut v15: i64; // stack - 0xc8 | stack - 0xd0 | x0 | x19
  let mut v16: *mut u8; // x0
  let mut v17: i64; // stack - 0xc8 | x21 | x25 | x28 | x8
  let mut v18: i64; // x19
  let mut v19: u64; // stack - 0x118 | stack - 0x128 | stack - 0xd8 | stack - 0xe8 | x19 | x21 | x23
  let mut v20: u64; // x0 | x22
  let mut v21: i64; // stack - 0x1f8 | stack - 0xb0 | x1 | x22 | x8 | x9
  let mut v22: *mut (); // stack - 0xe0 | x0 | x23 | x24
  let mut v23: u64; // stack - 0x1f0 | stack - 0xd0 | x0 | x24 | x9
  let mut v24: *mut (); // x25
  let mut v25: i64; // stack - 0x120 | stack - 0xc0 | x27 | x8
  let mut v26: [u8; 16]; // q0 | ram 0x10774e700 | stack - 0x1f0 | x1:x0
  let mut v27: u64; // q1 | stack - 0x1d0
  let mut v28: u64; // d0 | stack - 0x1c8
  let mut v29: [u8; 16]; // d0 | q0 | ram 0x1096305f8 | stack - 0x1c0
  let mut v30: [u8; 16]; // d1 | q0 | q1 | ram 0x109630608 | stack - 0x1b0
  let mut v31: i64; // stack - 0x198 | x1 | x8
  let mut v32: u64; // d1 | stack - 0x138 | stack - 0x180 | stack - 0xb8 | x8
  let mut v33: i64; // q1 | stack - 0x178 | stack - 0xb0
  let mut v34: [u8; 16]; // d0 | q0 | stack - 0x170 | stack - 0xa0 | stack - 0xa8
  let mut v35: [u8; 16]; // d1 | q1 | stack - 0x160 | stack - 0x90 | stack - 0x98
  let mut v36: u64; // stack - 0x150 | stack - 0x88 | x8
  let mut v37: *mut [u8; 16]; // stack - 0x140 | x0
  let mut v38: u64; // stack - 0x138 | x8
  let mut v39: i64; // d0 | stack - 0x110 | stack - 0x170 | stack - 0xb0
  let mut v40: u64; // q0 | stack - 0x108 | stack - 0x168 | stack - 0xa8
  let mut v41: u64; // d1 | stack - 0x100 | stack - 0x160 | stack - 0xa0
  let mut v42: u64; // d0 | stack - 0x150 | stack - 0x90 | stack - 0xf0 | x8
  let mut v43: u64; // q0 | stack - 0x88 | stack - 0xd8 | stack - 0xe8 | x1 | x23
  let mut v44: *mut (); // d1 | stack - 0x80 | stack - 0xe0 | x0 | x24
  let mut v45: u64; // q1 | stack - 0x78 | stack - 0xd8 | stack - 0xe8 | x23
  let mut v46: [u8; 16]; // d1 | q0 | q1 | stack - 0x120 | stack - 0x188 | stack - 0x208 | stack - 0xc0 | x27 | x8 | x9
  let mut v47: i64; // d0 | q1 | stack - 0x110 | stack - 0x1f8 | stack - 0xb0 | x8 | x9
  let mut v48: u64; // q0 | stack - 0x108 | stack - 0xa8
  let mut v49: u64; // d1 | stack - 0x100 | stack - 0xa0
  let mut v50: u64; // q1 | stack - 0x98 | stack - 0xf8
  let mut v51: u64; // d0 | stack - 0x90 | stack - 0xf0
  let mut v52: u64; // q0 | stack - 0x88 | stack - 0xe8 | x1 | x8
  let mut v53: *mut (); // d1 | stack - 0x80 | stack - 0xe0
  let mut v54: u64; // q1 | stack - 0x78 | stack - 0xd8
  
  v13 = (*dat_1099fcff8)() as *mut struct_12;
  if (*v13).field_0x10 != 0x1 { // branch-flip
    v26 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v31 = SUB168(v26,8);
    v5 = SUB168(v26,0);
    (*v13).field_0x8 = v31;
    (*v13).field_0x10 = 1;
  }
  else {
    v5 = (*v13).field_0x0;
    v31 = (*v13).field_0x8;
  }
  (*v13).field_0x0 = v5 + 1;
  v8 = 0;
  v27 = 8;
  v28 = 0;
  v29._0_16_ = dat_1096305f8;
  v30._0_16_ = dat_109630608;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut [u8; 16];
  if v14 != core::ptr::null_mut__ { // branch-flip
    *(&mut (*v14)[4] as *mut u16) = 0x6e6f;
    *(*v14 as *mut u32) = 0x73616572;
    v6 = 6;
    v37 = v14;
    v38 = 6;
    v19 = *((a1 as i64 + 0x10) as *mut u64);
    if 0 <= (v19 as i64) {
      /* kuna: unstructured goto to label_1025ffdd4 */ panic!("kuna: unstructured goto to label_1025ffdd4");
    }
    v23 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v23,v19);
// label_1025ffdd4:
      if v19 == 0 {
        v11._0_8_ = 0x1 as *mut ();
        /* kuna: unstructured goto to label_1025ffe0c */ panic!("kuna: unstructured goto to label_1025ffe0c");
      }
      v22 = *((a1 as i64 + 8) as *mut *mut ());
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v23 = 1;
      v11._0_8_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,1) as *mut ();
      if !(v11._0_8_ == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v11._0_8_,v22,v19);
// label_1025ffe0c:
    v10._8_8_ = v19;
    v10._0_8_ = 0x8000000000000003;
    v11._8_8_ = v19;
    v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v5,&mut v6);
    v9._0_8_ = v6;
    v9._8_8_ = v37;
    v32 = v38;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&mut v8,v23,v9,v10);
    v9._8_8_ = v46._0_8_ as *mut [u8; 16];
    v9._0_8_ = v7._8_8_;
    v32 = v46._8_8_;
    v33 = v47;
    v34._8_8_ = v49;
    v34._0_8_ = v48;
    v35._8_8_ = v51;
    v35._0_8_ = v50;
    v36 = v52;
    if v7._8_8_ != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut [u8; 16];
    if v14 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1026007f4 */ panic!("kuna: unstructured goto to label_1026007f4");
    }
    *v14 = dat_107790190;
    v6 = 0x10;
    v37 = v14;
    v38 = 0x10;
    __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1q_EE9from_iterINtNtNtB2e_8adapters3map3MapINtNtNtB2g_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb7history29HistoryRejectedPayloadVariantENCNvCs8IpwkmZUuEM_11thread_view30rejection_diagnostics_metadatas_0EEB5s_(v7,*((a1 as i64 + 0x20) as *mut i64),*((a1 as i64 + 0x20) as *mut i64) + *((a1 as i64 + 0x28) as *mut i64) * 0x20);
    v21 = v47;
    v23 = v7._0_8_;
    v3 = v7._8_8_;
    v25 = v46._0_8_;
    v4 = v46._8_8_;
    __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB4_10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer13serialize_map(v7,1,v49);
    if v7._0_8_ != -2 {
      v39 = v47;
      v40 = v48;
      v41 = v49;
      v12 = v50;
      v42 = v51;
      v43 = v52;
      v44 = v53;
      v45 = v54;
      v18 = v25 * 0x68;
      v20 = 1;
      v10._0_16_ = v7._0_16_;
      v11._0_16_ = v46._0_16_;
      v17 = v3;
      loop {
        if v18 == 0 {
// label_1025ffff8:
          v47 = v39;
          v48 = v40;
          v49 = v41;
          v50 = v12;
          v51 = v42;
          v52 = v43;
          v53 = v44;
          v54 = v45;
          v7._0_16_ = v10._0_16_;
          v46._0_16_ = v11._0_16_;
          __RNvXs4_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB5_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap3end(v9,v7);
          if v9._0_8_ != -1 {
            v39 = v34._0_8_;
            v40 = v34._8_8_;
            v41 = v35._0_8_;
            v12 = v35._8_8_;
            v42 = v36;
            v11._8_8_ = v33;
            v11._0_8_ = v32 as *mut ();
            v10._0_16_ = v9._0_16_;
            v20 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v5,&mut v6);
            v9._0_8_ = v6;
            v9._8_8_ = v37;
            v32 = v38;
            __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&mut v8,v20,v9,v10);
            v9._8_8_ = v46._0_8_ as *mut [u8; 16];
            v9._0_8_ = v7._8_8_;
            v32 = v46._8_8_;
            v33 = v47;
            v34._8_8_ = v49;
            v34._0_8_ = v48;
            v35._8_8_ = v51;
            v35._0_8_ = v50;
            v36 = v52;
            if v7._8_8_ != -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
            }
            if v21 != 0 {
              v17 = v21 * 8 + 8;
              v21 = v21 + v17 + 9;
              if v21 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4 - v17,v21,8);
              }
            }
            if v25 != 0 {
              v21 = v3 + 0x18;
              loop {
                if *((v21 + -0x18) as *mut i64) != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v21 + -0x10) as *mut u64),*((v21 + -0x18) as *mut i64),1);
                }
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v21);
                v21 += 0x68;
                v25 -= 1;
                if !(v25 != 0) {
                  break;
                }
              }
            }
            if v23 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v23 * 0x68,8);
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd,1) as *mut [u8; 16];
            v26 = dat_10774e700;
            if v14 != core::ptr::null_mut__ {
              *(*v14 as *mut u64) = CONCAT35(s_107e34e79._5_3_,s_107e34e79._0_5_);
              *(&mut (*v14)[5] as *mut u64) = CONCAT53(s_107e34e79._8_5_,s_107e34e79._5_3_);
              v6 = 0xd;
              v37 = v14;
              v38 = 0xd;
              v10._0_16_ = dat_10774e700;
              v11._0_8_ = *((a1 as i64 + 0x30) as *mut u64) as *mut ();
              v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v5,&mut v6);
              v9._0_8_ = v6;
              v9._8_8_ = v37;
              v32 = v38;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&mut v8,v23,v9,v10);
              v9._8_8_ = v46._0_8_ as *mut [u8; 16];
              v9._0_8_ = v7._8_8_;
              v32 = v46._8_8_;
              v33 = v47;
              v34._8_8_ = v49;
              v34._0_8_ = v48;
              v35._8_8_ = v51;
              v35._0_8_ = v50;
              v36 = v52;
              if v7._8_8_ != -1 {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17,1) as *mut [u8; 16];
              if v14 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1026008ac */ panic!("kuna: unstructured goto to label_1026008ac");
              }
              *(*v14 as *mut u64) = s_107e34e79._13_8_;
              *(&mut (*v14)[8] as *mut u64) = CONCAT17(s_107e34e79[0x1c],s_107e34e79._21_7_);
              *(&mut (*v14)[0xf] as *mut u64) = CONCAT71(s_107e34e79._29_7_,s_107e34e79[0x1c]);
              v6 = 0x17;
              v37 = v14;
              v38 = 0x17;
              v19 = *((a1 as i64 + 0x40) as *mut u64);
              v25 = 0;
              if v19 <= *((a1 as i64 + 0x48) as *mut u64) {
                v25 = *((a1 as i64 + 0x48) as *mut u64) - v19;
              }
              v10._0_16_ = v26;
              v11._0_8_ = v25 as *mut ();
              v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v5,&mut v6);
              v9._0_8_ = v6;
              v9._8_8_ = v37;
              v32 = v38;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&mut v8,v23,v9,v10);
              v9._8_8_ = v46._0_8_ as *mut [u8; 16];
              v9._0_8_ = v7._8_8_;
              v32 = v46._8_8_;
              v33 = v47;
              v34._8_8_ = v49;
              v34._0_8_ = v48;
              v35._8_8_ = v51;
              v35._0_8_ = v50;
              v36 = v52;
              if v7._8_8_ != -1 {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut [u8; 16];
              if v14 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1026008b8 */ panic!("kuna: unstructured goto to label_1026008b8");
              }
              *(*v14 as *mut u64) = s_107e34e79._36_8_;
              *(&mut (*v14)[8] as *mut u64) = CONCAT35(s_107e34e79._49_3_,s_107e34e79._44_5_);
              *(&mut (*v14)[0xd] as *mut u64) = CONCAT53(s_107e34e79._52_5_,s_107e34e79._49_3_);
              v6 = 0x15;
              v37 = v14;
              v38 = 0x15;
              v25 = 0;
              if v19 <= *((a1 as i64 + 0x50) as *mut u64) {
                v25 = *((a1 as i64 + 0x50) as *mut u64) - v19;
              }
              v10._0_16_ = v26;
              v11._0_8_ = v25 as *mut ();
              v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v5,&mut v6);
              v9._0_8_ = v6;
              v9._8_8_ = v37;
              v32 = v38;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&mut v8,v23,v9,v10);
              v9._8_8_ = v46._0_8_ as *mut [u8; 16];
              v9._0_8_ = v7._8_8_;
              v32 = v46._8_8_;
              v33 = v47;
              v34._8_8_ = v49;
              v34._0_8_ = v48;
              v35._8_8_ = v51;
              v35._0_8_ = v50;
              v36 = v52;
              if v7._8_8_ != -1 {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,1) as *mut [u8; 16];
              if v14 == core::ptr::null_mut__ {
// label_102600894:
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x18);
                /* kuna: unstructured goto to label_1026008a0 */ panic!("kuna: unstructured goto to label_1026008a0");
              }
              *v14 = s_107e34e79._57_16_;
              *(v14[1] as *mut u64) = s_107e34e79._73_8_;
              v6 = 0x18;
              v37 = v14;
              v38 = 0x18;
              v10[8] = *((a1 as i64 + 0x68) as *mut u8);
              v10._0_8_ = 0x8000000000000001;
              v10._9_7_ = 0;
              v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v5,&mut v6);
              v9._0_8_ = v6;
              v9._8_8_ = v37;
              v32 = v38;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&mut v8,v23,v9,v10);
              v9._8_8_ = v46._0_8_ as *mut [u8; 16];
              v9._0_8_ = v7._8_8_;
              v32 = v46._8_8_;
              v33 = v47;
              v34._8_8_ = v49;
              v34._0_8_ = v48;
              v35._8_8_ = v51;
              v35._0_8_ = v50;
              v36 = v52;
              if v7._8_8_ != -1 {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut [u8; 16];
              if v14 != core::ptr::null_mut__ {
                *v14 = dat_1077901a0;
                v6 = 0x10;
                v37 = v14;
                v38 = 0x10;
                v10[8] = *((a1 as i64 + 0x69) as *mut u8);
                v10._0_8_ = 0x8000000000000001;
                v10._9_7_ = 0;
                v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v5,&mut v6);
                v9._0_8_ = v6;
                v9._8_8_ = v37;
                v32 = v38;
                __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&mut v8,v23,v9,v10);
                v9._8_8_ = v46._0_8_ as *mut [u8; 16];
                v9._0_8_ = v7._8_8_;
                v32 = v46._8_8_;
                v33 = v47;
                v34._8_8_ = v49;
                v34._0_8_ = v48;
                v35._8_8_ = v51;
                v35._0_8_ = v50;
                v36 = v52;
                if v7._8_8_ != -1 {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
                }
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,1) as *mut [u8; 16];
                v2 = v11._0_16_;
                if v14 != core::ptr::null_mut__ {
                  *(*v14 as *mut u64) = s_107e34e79._81_8_;
                  *(&mut (*v14)[8] as *mut u64) = s_107e34e79._89_8_;
                  *(v14[1] as *mut u64) = s_107e34e79._97_8_;
                  v6 = 0x18;
                  v37 = v14;
                  v38 = 0x18;
                  v11._4_4_ = 0;
                  v11._0_4_ = *((a1 as i64 + 0x58) as *mut u32);
                  v10._0_16_ = v26;
                  v11._8_8_ = SUB168(v2,8);
                  v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v5,&mut v6);
                  v9._0_8_ = v6;
                  v9._8_8_ = v37;
                  v32 = v38;
                  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&mut v8,v23,v9,v10);
                  v9._8_8_ = v46._0_8_ as *mut [u8; 16];
                  v9._0_8_ = v7._8_8_;
                  v32 = v46._8_8_;
                  v33 = v47;
                  v34._8_8_ = v49;
                  v34._0_8_ = v48;
                  v35._8_8_ = v51;
                  v35._0_8_ = v50;
                  v36 = v52;
                  if v7._8_8_ != -1 {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
                  }
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1) as *mut [u8; 16];
                  v2 = v11._0_16_;
                  if v14 != core::ptr::null_mut__ {
                    *(v14[1] as *mut u32) = 0x64657565;
                    *(*v14 as *mut u64) = s_107e34e79._105_8_;
                    *(&mut (*v14)[8] as *mut u64) = s_107e34e79._113_8_;
                    v6 = 0x14;
                    v37 = v14;
                    v38 = 0x14;
                    v11._4_4_ = 0;
                    v11._0_4_ = *((a1 as i64 + 0x5c) as *mut u32);
                    v10._0_16_ = v26;
                    v11._8_8_ = SUB168(v2,8);
                    v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v5,&mut v6);
                    v9._0_8_ = v6;
                    v9._8_8_ = v37;
                    v32 = v38;
                    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&mut v8,v23,v9,v10);
                    v9._8_8_ = v46._0_8_ as *mut [u8; 16];
                    v9._0_8_ = v7._8_8_;
                    v32 = v46._8_8_;
                    v33 = v47;
                    v34._8_8_ = v49;
                    v34._0_8_ = v48;
                    v35._8_8_ = v51;
                    v35._0_8_ = v50;
                    v36 = v52;
                    if v7._8_8_ != -1 {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
                    }
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1) as *mut [u8; 16];
                    v2 = v11._0_16_;
                    if v14 != core::ptr::null_mut__ {
                      *(v14[1] as *mut u32) = 0x68737570;
                      *(*v14 as *mut u64) = s_107e34e79._125_8_;
                      *(&mut (*v14)[8] as *mut u64) = s_107e34e79._133_8_;
                      v6 = 0x14;
                      v37 = v14;
                      v38 = 0x14;
                      v11._4_4_ = 0;
                      v11._0_4_ = *((a1 as i64 + 0x60) as *mut u32);
                      v10._0_16_ = v26;
                      v11._8_8_ = SUB168(v2,8);
                      v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v5,&mut v6);
                      v9._0_8_ = v6;
                      v9._8_8_ = v37;
                      v32 = v38;
                      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&mut v8,v23,v9,v10);
                      v9._8_8_ = v46._0_8_ as *mut [u8; 16];
                      v9._0_8_ = v7._8_8_;
                      v32 = v46._8_8_;
                      v33 = v47;
                      v34._8_8_ = v49;
                      v34._0_8_ = v48;
                      v35._8_8_ = v51;
                      v35._0_8_ = v50;
                      v36 = v52;
                      if v7._8_8_ != -1 {
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
                      }
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1) as *mut u8;
                      v2 = v11._0_16_;
                      if v16 != core::ptr::null_mut__ {
                        v16[0x10] = b'o';
                        v16[0x11] = b'u';
                        v16[0x12] = b'n';
                        v16[0x13] = b't';
                        *(v16 as *mut u64) = s_107e34e79._145_8_;
                        *(&mut v16[8] as *mut u64) = s_107e34e79._153_8_;
                        v6 = 0x14;
                        v37 = v16 as *mut [u8; 16];
                        v38 = 0x14;
                        v11._4_4_ = 0;
                        v11._0_4_ = *((a1 as i64 + 100) as *mut u32);
                        v10._0_16_ = v26;
                        v11._8_8_ = SUB168(v2,8);
                        v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v5,&mut v6);
                        v9._0_8_ = v6;
                        v9._8_8_ = v37;
                        v32 = v38;
                        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&mut v8,v23,v9,v10);
                        v9._8_8_ = v46._0_8_ as *mut [u8; 16];
                        v9._0_8_ = v7._8_8_;
                        v32 = v46._8_8_;
                        v33 = v47;
                        v34._8_8_ = v49;
                        v34._0_8_ = v48;
                        v35._8_8_ = v51;
                        v35._0_8_ = v50;
                        v36 = v52;
                        if v7._8_8_ != -1 {
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
                        }
                        a0[4] = v29._8_8_;
                        a0[5] = v30._0_8_;
                        a0[6] = v30._8_8_;
                        a0[7] = v5;
                        a0[8] = v31;
                        *a0 = v8;
                        a0[1] = v27;
                        a0[2] = v28;
                        a0[3] = v29._0_8_;
                        return;
                      }
                    }
                  }
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x14);
                }
                /* kuna: unstructured goto to label_102600894 */ panic!("kuna: unstructured goto to label_102600894");
              }
              /* kuna: unstructured goto to label_1026007f4 */ panic!("kuna: unstructured goto to label_1026007f4");
            }
// label_1026008a0:
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xd);
// label_1026008ac:
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
// label_1026008b8:
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
          }
          v15 = v9._8_8_ as i64;
          /* kuna: unstructured goto to label_102600804 */ panic!("kuna: unstructured goto to label_102600804");
        }
        if v10._0_8_ == -1 {
          __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_codeserialize_value_called_before_serialize_key_,0x28,0x109650f88);
          /* kuna: unstructured goto to label_1026007e8 */ panic!("kuna: unstructured goto to label_1026007e8");
        }
        v19 = *((v17 + 0x10) as *mut u64);
        if (v19 as i64) < 0 {
          v20 = 0;
// label_1025fffec:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v20,v19);
          /* kuna: unstructured goto to label_1025ffff8 */ panic!("kuna: unstructured goto to label_1025ffff8");
        }
        if v19 != 0 { // branch-flip
          v24 = *((v17 + 8) as *mut *mut ());
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,1) as *mut ();
          if v22 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1025fffec */ panic!("kuna: unstructured goto to label_1025fffec");
          }
          memcpy(v22,v24,v19);
        }
        else {
          v22 = 0x1 as *mut ();
        }
        if v43 != 0xffffffffffffffff {
          if v43 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v43,1);
          }
        }
        v1 = v17 + 0x68;
        v43 = v19;
        v44 = v22;
        v45 = v19;
        v15 = __RINvXs4_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB6_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_valueNtB8_5ValueECs8IpwkmZUuEM_11thread_view(v10,v17 + 0x18);
        v18 -= 0x68;
        v17 = v1;
        if !(v15 == 0) {
          break;
        }
      }
      if v10._0_8_ != -1 {
        /* kuna: unstructured goto to label_10260082c */ panic!("kuna: unstructured goto to label_10260082c");
      }
      if v10._8_8_ != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v10 as u64 | 8);
      }
      /* kuna: unstructured goto to label_102600804 */ panic!("kuna: unstructured goto to label_102600804");
    }
  }
  else {
// label_1026007e8:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
// label_1026007f4:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
  }
  v15 = v7._8_8_;
// label_102600804:
  loop {
    v7._0_8_ = v15;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valuethread_view::thread_connectivity::ThreadConnectivityDetails_,0x2b,v7,0x1096369b8,0x109636758);
// label_10260082c:
    __RINvMsa_NtCsftEwoegLXVZ_9hashbrown3rawNtB6_13RawTableInner16drop_inner_tablejNtNtNtNtCs1ndTrUC6f4R_14allocator_api26stable5alloc6global6GlobalECs8IpwkmZUuEM_11thread_view(&mut v11[8],&mut v12,8,8);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtNtB7_6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v10);
    if v10._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10._8_8_,v10._0_8_ * 0x68,8);
    }
    if (v43 != 0xffffffffffffffff && (v43 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v43,1);
    }
  }
}
