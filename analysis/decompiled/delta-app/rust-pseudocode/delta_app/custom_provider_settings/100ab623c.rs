// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::custom_provider_settings::CustomModelForm>::new
// Address: 0x100ab623c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs8hsSsqM5tuH_9delta_app24custom_provider_settingsNtB5_15CustomModelForm3new(mut a0: *mut struct_150, mut a1: *mut (), mut a2: u8, mut a3: u8, mut a4: u64) // return-dupe
{
  let mut v1: u8; // stack - 0x104 | w1 | w2 | w21 | w28
  let mut v2: u8; // w28
  let mut v3: [u8; 16]; // q1 | stack - 0xa0
  let mut v4: u64; // d0 | stack - 0x100
  let mut v5: u64; // d0 | stack - 0xe0
  let mut v6: u64; // d0 | stack - 0xc0
  let mut v7: i64; // stack - 0x80 | x1
  let mut v8: *mut (); // x0 | x25
  let mut v9: *mut (); // x0 | x26 | x27 | x28
  let mut v10: *mut (); // x0 | x28
  let mut v11: u8; // w8
  let mut v12: u64; // x0 | x1 | x20 | x24 | x8
  let mut v13: u64; // x20
  let mut v14: i64; // x1 | x26
  let mut v15: u64; // stack - 0x78 | x26 | x27
  let mut v16: [u8; 16]; // x1:x0
  let mut v17: u64; // q0 | stack - 0xf8
  let mut v18: u64; // d1 | stack - 0xf0
  let mut v19: u64; // q1 | stack - 0xe8
  let mut v20: u64; // q0 | stack - 0xd8
  let mut v21: u64; // d1 | stack - 0xd0
  let mut v22: u64; // q1 | stack - 0xc8
  let mut v23: u64; // q0 | stack - 0xb8
  let mut v24: u64; // d1 | stack - 0xb0
  let mut v25: u64; // q1 | stack - 0xa8
  let mut v26: [u8; 16]; // q0 | stack - 0x90
  let mut v27: u64; // stack - 0x78 | x26
  let mut v28: u64; // stack - 0x70 | x3
  
  v13 = 100000;
  v16 = __RNvMsf_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impy4__fmt(100000,v3,0x14);
  v12 = SUB168(v16,8);
  if 0 <= (v12 as i64) { // branch-flip
    if v12 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = 1;
      v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1) as *mut ();
      if v8 != core::ptr::null_mut__ {
        memcpy(v8,SUB168(v16,0),v12);
        if a1 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100ab62d4 */ panic!("kuna: unstructured goto to label_100ab62d4");
        }
        /* kuna: unstructured goto to label_100ab6364 */ panic!("kuna: unstructured goto to label_100ab6364");
      }
      /* kuna: unstructured goto to label_100ab63e8 */ panic!("kuna: unstructured goto to label_100ab63e8");
    }
    v8 = 0x1 as *mut ();
    if a1 == core::ptr::null_mut__ {
// label_100ab6364:
      __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(&mut v4,v8,v12,1,0,0,a4);
// label_100ab6384:
      if v12 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v12,1);
      }
      if a1 != core::ptr::null_mut__ {
        v13 = *((a1 as i64 + 0x30) as *mut u64);
      }
      v12 = v13 / 5;
      if v12 <= 2000 {
        v12 = 2000;
      }
      if v13 <= v12 {
        v12 = v13;
      }
      if 32000 <= v12 {
        v12 = 32000;
      }
      v16 = __RNvMsf_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impy4__fmt(v12,v3,0x14);
      v12 = SUB168(v16,8);
      v9 = SUB168(v16,0);
      if 0 <= (v12 as i64) {
        /* kuna: unstructured goto to label_100ab63f4 */ panic!("kuna: unstructured goto to label_100ab63f4");
      }
      /* kuna: unstructured goto to label_100ab63e4 */ panic!("kuna: unstructured goto to label_100ab63e4");
    }
// label_100ab62d4:
    v16 = __RNvMsf_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impy4__fmt(*((a1 as i64 + 0x30) as *mut u64),v3,0x14);
    v14 = SUB168(v16,8);
    if v14 < 0 {
      /* kuna: unstructured goto to label_100ab644c */ panic!("kuna: unstructured goto to label_100ab644c");
    }
    if v14 == 0 {
      /* kuna: unstructured goto to label_100ab6364 */ panic!("kuna: unstructured goto to label_100ab6364");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,1) as *mut ();
    v1 = a3;
    v2 = 1;
    if v9 != core::ptr::null_mut__ {
      memcpy(v9,SUB168(v16,0),v14);
      __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(&mut v4,v8,v12,v9,v14,0,a4);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v14,1);
      /* kuna: unstructured goto to label_100ab6384 */ panic!("kuna: unstructured goto to label_100ab6384");
    }
  }
  else {
// label_100ab63e4:
    v15 = 0;
// label_100ab63e8:
    loop {
      v9 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v15,v12) as *mut ();
// label_100ab63f4:
      if v12 == 0 {
        v8 = 0x1 as *mut ();
        if a1 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100ab6434 */ panic!("kuna: unstructured goto to label_100ab6434");
        }
        /* kuna: unstructured goto to label_100ab64c8 */ panic!("kuna: unstructured goto to label_100ab64c8");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = 1;
      v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1) as *mut ();
      if !(v8 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v8,v9,v12);
    if a1 == core::ptr::null_mut__ {
// label_100ab64c8:
      __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(&mut v5,v8,v12,1,0,0,a4);
      /* kuna: unstructured goto to label_100ab64e8 */ panic!("kuna: unstructured goto to label_100ab64e8");
    }
// label_100ab6434:
    v16 = __RNvMsf_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impy4__fmt(*((a1 as i64 + 0x38) as *mut u64),v3,0x14);
    v14 = SUB168(v16,8);
    v9 = SUB168(v16,0);
    if 0 <= v14 {
      /* kuna: unstructured goto to label_100ab645c */ panic!("kuna: unstructured goto to label_100ab645c");
    }
// label_100ab644c:
    v1 = a2;
    v2 = 0;
  }
  loop {
    a3 = v2;
    a2 = v1;
    v9 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a3,v14) as *mut ();
// label_100ab645c:
    if v14 == 0 {
      /* kuna: unstructured goto to label_100ab64c8 */ panic!("kuna: unstructured goto to label_100ab64c8");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,1) as *mut ();
    v1 = a2;
    v2 = 1;
    if !(v10 == core::ptr::null_mut__) {
      break;
    }
  }
  memcpy(v10,v9,v14);
  __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(&mut v5,v8,v12,v10,v14,0,a4);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v14,1);
// label_100ab64e8:
  if v12 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v12,1);
  }
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v3,&mut v5);
  v16 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app27llm_providers_settings_page24LlmProvidersSettingsPageE7observeNtCs6PNnNduvsdy_10text_input9TextInputNCNvMs0_NtBX_24custom_provider_settingsNtB37_15CustomModelForm3news1_0EBX_(a4,&mut v4,v3);
  if a1 != core::ptr::null_mut__ { // branch-flip
    __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(&mut v6,0x1078044b2,0x11,*((a1 as i64 + 8) as *mut u64),*((a1 as i64 + 0x10) as *mut u64),0,a4);
    __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs8hsSsqM5tuH_9delta_app(&mut v7,*((a1 as i64 + 0x20) as *mut u64),*((a1 as i64 + 0x28) as *mut u64),0x107803d10,2);
    __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(v3,0x1078044c3,0x11,v27,v28,0,a4);
    a2 = *((a1 as i64 + 0x40) as *mut u8);
    a3 = *((a1 as i64 + 0x41) as *mut u8);
    v11 = *((a1 as i64 + 0x42) as *mut u8);
    v15 = v27;
  }
  else {
    v15 = 1;
    __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(&mut v6,0x1078044b2,0x11,1,0,0,a4);
    __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(v3,0x1078044c3,0x11,1,0,0,a4);
    v7 = 0;
    v11 = 1;
  }
  (*a0).field_0x60 = v6;
  (*a0).field_0x68 = v23;
  (*a0).field_0x70 = v24;
  (*a0).field_0x78 = v25;
  (*a0).field_0x80 = v4;
  (*a0).field_0x88 = v17;
  (*a0).field_0x90 = v18;
  (*a0).field_0x98 = v19;
  (*a0).field_0xa0 = v5;
  (*a0).field_0xa8 = v20;
  (*a0).field_0xb0 = v21;
  (*a0).field_0xb8 = v22;
  *((*a0).field_0xc0 as *mut [u8; 16]) = v3._0_16_;
  *(&mut (*a0).field_0xc0[0x10] as *mut [u8; 16]) = v26._0_16_;
  (*a0).field_0xf0 = a2 & 1;
  (*a0).field_0xf1 = a3 & 1;
  (*a0).field_0xf2 = v11;
  (*a0).field_0x0 = 0xffffffffffffffff;
  (*a0).field_0xe0 = SUB168(v16,0);
  (*a0).field_0xe8 = SUB168(v16,8);
  if v7 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v7,1);
    return;
  }
  return;
}
