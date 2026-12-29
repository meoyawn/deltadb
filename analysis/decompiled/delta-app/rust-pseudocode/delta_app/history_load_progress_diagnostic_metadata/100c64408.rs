// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::history_load_progress_diagnostic_metadata
// Address: 0x100c64408; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8hsSsqM5tuH_9delta_app41history_load_progress_diagnostic_metadata(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: [u8; 8]; // stack - 0x90
  let mut v2: u64; // d1 | stack - 0x188
  let mut v3: u64; // stack - 0xf8
  let mut v4: [u8; 16]; // q0 | ram 0x10774e700 | ram 0x10774e710 | ram 0x107805e40 | ram 0x107805e50 | ram 0x107805e60 | ram 0x107805e70 | ram 0x107805e80 | ram 0x107805e90 | stack - 0x1a0 | stack - 0xe0 | x10 | x9
  let mut v5: i64; // d0 | stack - 0x140 | stack - 0x88 | x8
  let mut v6: *mut struct_12; // stack - 0x1a0 | x0 | x20 | x22 | x8
  let mut v7: *mut u8; // stack - 0xd0 | x0
  let mut v8: i64; // x8
  let mut v9: u64; // x22
  let mut v10: [u8; 16]; // q0 | ram 0x10774e700 | stack - 0x1a0 | x1:x0
  let mut v11: u64; // q1 | stack - 0x180
  let mut v12: u64; // d0 | stack - 0x178
  let mut v13: [u8; 16]; // d0 | q0 | ram 0x109547ce0 | stack - 0x170
  let mut v14: [u8; 16]; // d1 | q0 | q1 | ram 0x109547cf0 | stack - 0x160
  let mut v15: i64; // q1 | stack - 0x150 | x0
  let mut v16: i64; // stack - 0x148 | x1 | x8
  let mut v17: u64; // q0 | stack - 0x138 | stack - 0x80
  let mut v18: u64; // d1 | stack - 0x130 | stack - 0x78
  let mut v19: u64; // q1 | stack - 0x128 | stack - 0x70
  let mut v20: [u8; 16]; // q0 | stack - 0x120 | stack - 0x68
  let mut v21: [u8; 16]; // q1 | stack - 0x110 | stack - 0x58
  let mut v22: u64; // stack - 0x100 | stack - 0x48 | x8
  let mut v23: *mut u8; // stack - 0xf0 | x0
  let mut v24: u64; // stack - 0xe8
  let mut v25: *mut u8; // stack - 0xd0 | x0 | x8
  let mut v26: u64; // stack - 0xc8 | x8
  let mut v27: i64; // d0 | stack - 0x140 | stack - 0x88 | x8
  let mut v28: u64; // q0 | stack - 0x80
  let mut v29: u64; // d1 | stack - 0x78
  let mut v30: u64; // q1 | stack - 0x70
  let mut v31: [u8; 16]; // q0 | stack - 0x68
  let mut v32: [u8; 16]; // q1 | stack - 0x58
  let mut v33: u64; // stack - 0x48 | x8
  
  v9 = *a1;
  v8 = v9 - 2;
  if v9 <= 1 {
    v8 = 3;
  }
  if 3 <= v8 { // branch-flip
    if 4 < v8 {
      if v8 == 5 {
        v6 = (*dat_1099fcff8)() as *mut struct_12;
        if (*v6).field_0x10 != 0x1 { // branch-flip
          v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v16 = SUB168(v10,8);
          v15 = SUB168(v10,0);
          (*v6).field_0x8 = v16;
          (*v6).field_0x10 = 1;
        }
        else {
          v15 = (*v6).field_0x0;
          v16 = (*v6).field_0x8;
        }
        (*v6).field_0x0 = v15 + 1;
        v2 = 0;
        v11 = 8;
        v12 = 0;
        v13._0_16_ = dat_109547ce0;
        v14._0_16_ = dat_109547cf0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u8;
        if v7 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100c64d98 */ panic!("kuna: unstructured goto to label_100c64d98");
        }
        builtin_strncpy(v7,_stage_,5);
        v3 = 5;
        v23 = v7;
        v24 = 5;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut u8;
        if v7 != core::ptr::null_mut__ {
          *(v7 as *mut u64) = dat_107809bfe;
          *(&mut v7[8] as *mut u64) = CONCAT35(dat_107809c0b,dat_107809c06);
          *(&mut v7[0xd] as *mut u64) = CONCAT53(dat_107809c0e,dat_107809c0b);
          v4._0_16_ = dat_107805e50;
          v26 = 0x15;
// label_100c64c68:
          v25 = v7;
// label_100c64c6c:
          __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v1,&mut v2,&mut v3,v4);
          v5 = v27;
          v17 = v28;
          v18 = v29;
          v19 = v30;
          v20._0_16_ = v31._0_16_;
          v21._0_16_ = v32._0_16_;
          v22 = v33;
          if v27 != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v5);
          }
          a0[4] = v13._8_8_;
          a0[5] = v14._0_8_;
          a0[6] = v14._8_8_;
          a0[7] = v15;
          a0[8] = v16;
          *a0 = v2;
          a0[1] = v11;
          a0[2] = v12;
          a0[3] = v13._0_8_;
          return;
        }
        /* kuna: unstructured goto to label_100c64dd4 */ panic!("kuna: unstructured goto to label_100c64dd4");
      }
      v6 = (*dat_1099fcff8)() as *mut struct_12;
      if (*v6).field_0x10 != 0x1 { // branch-flip
        v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v16 = SUB168(v10,8);
        v15 = SUB168(v10,0);
        (*v6).field_0x8 = v16;
        (*v6).field_0x10 = 1;
      }
      else {
        v15 = (*v6).field_0x0;
        v16 = (*v6).field_0x8;
      }
      (*v6).field_0x0 = v15 + 1;
      v2 = 0;
      v11 = 8;
      v12 = 0;
      v13._0_16_ = dat_109547ce0;
      v14._0_16_ = dat_109547cf0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u8;
      if v7 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_100c64d98 */ panic!("kuna: unstructured goto to label_100c64d98");
      }
      builtin_strncpy(v7,_stage_,5);
      v3 = 5;
      v23 = v7;
      v24 = 5;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1) as *mut u8;
      if v7 != core::ptr::null_mut__ {
        v7[0x10] = b'o';
        v7[0x11] = b'u';
        v7[0x12] = b'n';
        v7[0x13] = b'd';
        *(v7 as *mut u64) = dat_107809c13;
        *(&mut v7[8] as *mut u64) = dat_107809c1b;
        v4._0_16_ = dat_107805e40;
        v26 = 0x14;
        /* kuna: unstructured goto to label_100c64c68 */ panic!("kuna: unstructured goto to label_100c64c68");
      }
      /* kuna: unstructured goto to label_100c64df8 */ panic!("kuna: unstructured goto to label_100c64df8");
    }
    if v8 != 3 {
      v6 = (*dat_1099fcff8)() as *mut struct_12;
      if (*v6).field_0x10 != 0x1 { // branch-flip
        v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v16 = SUB168(v10,8);
        v15 = SUB168(v10,0);
        (*v6).field_0x8 = v16;
        (*v6).field_0x10 = 1;
      }
      else {
        v15 = (*v6).field_0x0;
        v16 = (*v6).field_0x8;
      }
      (*v6).field_0x0 = v15 + 1;
      v2 = 0;
      v11 = 8;
      v12 = 0;
      v13._0_16_ = dat_109547ce0;
      v14._0_16_ = dat_109547cf0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u8;
      if v7 == core::ptr::null_mut__ {
// label_100c64d98:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
// label_100c64da4:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9);
        /* kuna: unstructured goto to label_100c64db0 */ panic!("kuna: unstructured goto to label_100c64db0");
      }
      builtin_strncpy(v7,_stage_,5);
      v3 = 5;
      v23 = v7;
      v24 = 5;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1e,1) as *mut u8;
      if v7 != core::ptr::null_mut__ {
        *(v7 as *mut u64) = dat_107809be0;
        *(&mut v7[8] as *mut u64) = CONCAT26(dat_107809bee,dat_107809be8);
        *(&mut v7[0xe] as *mut u64) = CONCAT62(dat_107809bf0,dat_107809bee);
        *(&mut v7[0x16] as *mut u64) = dat_107809bf6;
        v4._0_16_ = dat_107805e60;
        v26 = 0x1e;
// label_100c64a84:
        v25 = v7;
        __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v1,&mut v2,&mut v3,v4);
        v5 = v27;
        v17 = v28;
        v18 = v29;
        v19 = v30;
        v20._0_16_ = v31._0_16_;
        v21._0_16_ = v32._0_16_;
        v22 = v33;
        if v27 != -1 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v5);
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u8;
        v10 = dat_10774e700;
        if v7 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100c64da4 */ panic!("kuna: unstructured goto to label_100c64da4");
        }
        v7[8] = b'd';
        *(v7 as *mut u64) = s_107809b70._50_8_;
        v3 = 9;
        v23 = v7;
        v24 = 9;
        v25 = a1[1] as *mut u8;
        v4._0_16_ = dat_10774e700;
        __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v1,&mut v2,&mut v3,v4);
        v5 = v27;
        v17 = v28;
        v18 = v29;
        v19 = v30;
        v20._0_16_ = v31._0_16_;
        v21._0_16_ = v32._0_16_;
        v22 = v33;
        if v27 != -1 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v5);
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u8;
        if v7 != core::ptr::null_mut__ {
          builtin_strncpy(v7,_total_,5);
          v3 = 5;
          v23 = v7;
          v24 = 5;
          v25 = a1[2] as *mut u8;
          v4._0_16_ = v10;
          /* kuna: unstructured goto to label_100c64ba4 */ panic!("kuna: unstructured goto to label_100c64ba4");
        }
        /* kuna: unstructured goto to label_100c64d98 */ panic!("kuna: unstructured goto to label_100c64d98");
      }
      /* kuna: unstructured goto to label_100c64dec */ panic!("kuna: unstructured goto to label_100c64dec");
    }
    v6 = (*dat_1099fcff8)() as *mut struct_12;
    if (*v6).field_0x10 != 0x1 { // branch-flip
      v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v16 = SUB168(v10,8);
      v15 = SUB168(v10,0);
      (*v6).field_0x8 = v16;
      (*v6).field_0x10 = 1;
    }
    else {
      v15 = (*v6).field_0x0;
      v16 = (*v6).field_0x8;
    }
    (*v6).field_0x0 = v15 + 1;
    v2 = 0;
    v11 = 8;
    v12 = 0;
    v13._0_16_ = dat_109547ce0;
    v14._0_16_ = dat_109547cf0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u8;
    if v7 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100c64d98 */ panic!("kuna: unstructured goto to label_100c64d98");
    }
    builtin_strncpy(v7,_stage_,5);
    v3 = 5;
    v23 = v7;
    v24 = 5;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x16,1) as *mut u8;
    if v7 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100c64dbc */ panic!("kuna: unstructured goto to label_100c64dbc");
    }
    *(v7 as *mut u64) = dat_107809bb0;
    *(&mut v7[8] as *mut u64) = CONCAT26(dat_107809bbe,dat_107809bb8);
    *(&mut v7[0xe] as *mut u64) = CONCAT62(dat_107809bc0,dat_107809bbe);
    v4._0_16_ = dat_107805e70;
    v25 = v7;
    v26 = 0x16;
    __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v1,&mut v2,&mut v3,v4);
    v5 = v27;
    v17 = v28;
    v18 = v29;
    v19 = v30;
    v20._0_16_ = v31._0_16_;
    v21._0_16_ = v32._0_16_;
    v22 = v33;
    if v27 != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v5);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf,1) as *mut u8;
    if v7 != core::ptr::null_mut__ {
      *(v7 as *mut u64) = CONCAT17(dat_107809bcd,dat_107809bc6);
      *(&mut v7[7] as *mut u64) = CONCAT71(dat_107809bce,dat_107809bcd);
      v3 = 0xf;
      v23 = v7;
      v24 = 0xf;
      v25 = a1[2] as *mut u8;
      v4._0_16_ = dat_10774e700;
      __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v1,&mut v2,&mut v3,v4);
      v5 = v27;
      v17 = v28;
      v18 = v29;
      v19 = v30;
      v20._0_16_ = v31._0_16_;
      v21._0_16_ = v32._0_16_;
      v22 = v33;
      if v27 != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v5);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut u8;
      if v7 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v7[7] = b'y';
      v7[8] = b't';
      v7[9] = b'e';
      v7[10] = b's';
      *(v7 as *mut u64) = dat_107809bd5;
      v3 = 0xb;
      v23 = v7;
      v24 = 0xb;
      v4._0_8_ = 0x8000000000000002;
      if v9 & 1 == 0 {
        v4._0_8_ = 0x8000000000000000;
      }
      v4._8_8_ = 0;
      v25 = a1[1] as *mut u8;
      /* kuna: unstructured goto to label_100c64c6c */ panic!("kuna: unstructured goto to label_100c64c6c");
    }
  }
  else {
    if v8 != 0 { // branch-flip
      if v8 == 1 {
        v6 = (*dat_1099fcff8)() as *mut struct_12;
        if (*v6).field_0x10 != 0x1 { // branch-flip
          v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v16 = SUB168(v10,8);
          v15 = SUB168(v10,0);
          (*v6).field_0x8 = v16;
          (*v6).field_0x10 = 1;
        }
        else {
          v15 = (*v6).field_0x0;
          v16 = (*v6).field_0x8;
        }
        (*v6).field_0x0 = v15 + 1;
        v2 = 0;
        v11 = 8;
        v12 = 0;
        v13._0_16_ = dat_109547ce0;
        v14._0_16_ = dat_109547cf0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u8;
        if v7 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100c64d98 */ panic!("kuna: unstructured goto to label_100c64d98");
        }
        builtin_strncpy(v7,_stage_,5);
        v3 = 5;
        v23 = v7;
        v24 = 5;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut u8;
        if v7 != core::ptr::null_mut__ {
          *(v7 as *mut u64) = dat_1078060c0;
          *(&mut v7[8] as *mut u64) = dat_1078060c8;
          v4._0_16_ = dat_10774e710;
          v25 = v7;
          v26 = 0x10;
          __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v1,&mut v2,&mut v3,v4);
          v5 = v27;
          v17 = v28;
          v18 = v29;
          v19 = v30;
          v20._0_16_ = v31._0_16_;
          v21._0_16_ = v32._0_16_;
          v22 = v33;
          if v27 != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v5);
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u8;
          if v7 != core::ptr::null_mut__ {
            v7[8] = b'd';
            *(v7 as *mut u64) = s_107809b70._23_8_;
            v3 = 9;
            v23 = v7;
            v24 = 9;
            v25 = a1[1] as *mut u8;
            v4._0_16_ = dat_10774e700;
// label_100c64ba4:
            /* kuna: unstructured goto to label_100c64c6c */ panic!("kuna: unstructured goto to label_100c64c6c");
          }
          /* kuna: unstructured goto to label_100c64da4 */ panic!("kuna: unstructured goto to label_100c64da4");
        }
        /* kuna: unstructured goto to label_100c64dc8 */ panic!("kuna: unstructured goto to label_100c64dc8");
      }
      v6 = (*dat_1099fcff8)() as *mut struct_12;
      if (*v6).field_0x10 != 0x1 { // branch-flip
        v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v16 = SUB168(v10,8);
        v15 = SUB168(v10,0);
        (*v6).field_0x8 = v16;
        (*v6).field_0x10 = 1;
      }
      else {
        v15 = (*v6).field_0x0;
        v16 = (*v6).field_0x8;
      }
      (*v6).field_0x0 = v15 + 1;
      v2 = 0;
      v11 = 8;
      v12 = 0;
      v13._0_16_ = dat_109547ce0;
      v14._0_16_ = dat_109547cf0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u8;
      if v7 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_100c64d98 */ panic!("kuna: unstructured goto to label_100c64d98");
      }
      builtin_strncpy(v7,_stage_,5);
      v3 = 5;
      v23 = v7;
      v24 = 5;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut u8;
      if v7 != core::ptr::null_mut__ {
        v7[0x10] = b'a';
        v7[0x11] = b's';
        *(v7 as *mut u64) = s_107809b70._32_8_;
        *(&mut v7[8] as *mut u64) = s_107809b70._40_8_;
        v4._0_16_ = dat_107805e80;
        v26 = 0x12;
        /* kuna: unstructured goto to label_100c64a84 */ panic!("kuna: unstructured goto to label_100c64a84");
      }
    }
    else {
      v6 = (*dat_1099fcff8)() as *mut struct_12;
      if (*v6).field_0x10 != 0x1 { // branch-flip
        v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v16 = SUB168(v10,8);
        v15 = SUB168(v10,0);
        (*v6).field_0x8 = v16;
        (*v6).field_0x10 = 1;
      }
      else {
        v15 = (*v6).field_0x0;
        v16 = (*v6).field_0x8;
      }
      (*v6).field_0x0 = v15 + 1;
      v2 = 0;
      v11 = 8;
      v12 = 0;
      v13._0_16_ = dat_109547ce0;
      v14._0_16_ = dat_109547cf0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u8;
      if v7 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_100c64d98 */ panic!("kuna: unstructured goto to label_100c64d98");
      }
      builtin_strncpy(v7,_stage_,5);
      v3 = 5;
      v23 = v7;
      v24 = 5;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17,1) as *mut u8;
      if v7 != core::ptr::null_mut__ {
        *(v7 as *mut u64) = s_107809b70._0_8_;
        *(&mut v7[8] as *mut u64) = CONCAT17(s_107809b70[0xf],s_107809b70._8_7_);
        *(&mut v7[0xf] as *mut u64) = CONCAT71(s_107809b70._16_7_,s_107809b70[0xf]);
        v4._0_16_ = dat_107805e90;
        v26 = 0x17;
        /* kuna: unstructured goto to label_100c64c68 */ panic!("kuna: unstructured goto to label_100c64c68");
      }
// label_100c64db0:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
// label_100c64dbc:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x16);
// label_100c64dc8:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
// label_100c64dd4:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12);
// label_100c64dec:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1e);
// label_100c64df8:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x14);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xf);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb);
}
