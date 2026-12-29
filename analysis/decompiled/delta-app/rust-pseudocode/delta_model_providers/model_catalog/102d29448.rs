// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::open_ai::OpenAiModelProvider, openai_subscribed::ChatGptModel>>::config
// Address: 0x102d29448; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE6configB4_(mut a0: *mut u64, mut a1: i64, mut a2: *mut u64)
{
  let mut v1: u8; // stack - 0x68 | w27
  let mut v2: u8; // stack - 0x66 | w28
  let mut v3: u8; // stack - 0x67 | w8
  let mut v4: u64; // d0 | stack - 0xb8
  let mut v5: u64; // q1 | stack - 0xa0
  let mut v6: *mut struct_3; // x0
  let mut v7: i64; // x21
  let mut v8: i64; // stack - 0x78 | stack - 0x88 | x22
  let mut v9: *mut (); // x23
  let mut v10: u64; // x24
  let mut v11: i64; // x25
  let mut v12: u64; // q0 | stack - 0x70 | x26
  let mut v13: u64; // q0 | stack - 0xb0
  let mut v14: u64; // d1 | stack - 0xa8
  let mut v15: u64; // d0 | stack - 0x98
  let mut v16: u64; // q0 | stack - 0x90
  let mut v17: u64; // d1 | stack - 0x78 | stack - 0x88 | x22
  let mut v18: *mut (); // q1 | stack - 0x80 | x0
  let mut v19: u64; // d0 | stack - 0x78 | stack - 0x88 | x22
  let mut v20: [u8; 5]; // stack - 0x65
  
  v6 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE3getBO_ECshdRJxU4jLHg_21delta_model_providers(a1 + 0x18,&mut a2[7]) as *mut struct_3;
  if v6 == core::ptr::null_mut__ {
    __RNvCseVDtDuS7p7U_14language_model17unavailable_error(a0,a2); // return-dupe, tail-call
    return;
  }
  v11 = (*v6).field_0x0;
  if v11 != 6 {
    /* kuna: unstructured goto to label_102d29590 */ panic!("kuna: unstructured goto to label_102d29590");
  }
  v7 = (*v6).field_0x8;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  a2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
  if a2 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x58); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,v7);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,v7 + 0x18);
  v8 = *((v7 + 0x40) as *mut u64);
  if v8 <= -1 {
    v10 = 0;
// label_102d294d0:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,v8);
    __RNvCseVDtDuS7p7U_14language_model17unavailable_error(a0,a2);
    return;
  }
  v12 = *((v7 + 0x48) as *mut u64);
  v1 = *((v7 + 0x50) as *mut u8);
  v2 = *((v7 + 0x52) as *mut u8);
  if v8 != 0 { // branch-flip
    v9 = *((v7 + 0x38) as *mut *mut ());
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = 1;
    v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,1) as *mut ();
    if v18 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d294d0 */ panic!("kuna: unstructured goto to label_102d294d0");
    }
    v17 = v8;
    memcpy(v18,v9,v8);
    v19 = v8;
  }
  else {
    v17 = 0;
    v18 = 0x1 as *mut ();
    v19 = 0;
  }
  v3 = *((v7 + 0x51) as *mut u8);
  a2[4] = v15;
  a2[5] = v16;
  a2[6] = v17;
  a2[7] = v18 as u64;
  *a2 = v4;
  a2[1] = v13;
  a2[2] = v14;
  a2[3] = v5;
  a2[8] = v19;
  a2[9] = v12;
  a2[10] = CONCAT53(v20,CONCAT12(v2,CONCAT11(v3,v1)));
// label_102d29590:
  a0[1] = v11;
  a0[2] = a2 as u64;
  *a0 = 0xffffffffffffffff;
  return;
}
