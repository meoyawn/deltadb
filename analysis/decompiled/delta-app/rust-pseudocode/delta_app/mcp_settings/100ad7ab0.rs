// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::mcp_settings::mcp_picker_matches
// Address: 0x100ad7ab0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app12mcp_settings18mcp_picker_matches(mut a0: *mut i64, mut a1: u64, mut a2: u64) // return-dupe
{
  let mut v1: i64; // d0 | stack - 0x90 | x8
  let mut v2: u64; // stack - 0x78 | x0
  let mut v3: *mut u64; // x0 | x22
  let mut v4: *mut (); // x0 | x23
  let mut v5: *mut (); // x0 | x21
  let mut v6: i64; // x1 | x20
  let mut v7: u64; // x24
  let mut v8: [u8; 16]; // x1:x0
  let mut v9: i64; // q0 | stack - 0x88
  let mut v10: i64; // stack - 0x80 | x8
  let mut v11: u64; // stack - 0x70 | x1
  let mut v12: [u8; 16]; // q0 | ram 0x1073976a0 | stack - 0x68
  let mut v13: [u8; 16]; // q1 | ram 0x107801830 | stack - 0x58
  let mut v14: u8; // stack - 0x48
  
  v8 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(a1,a2);
  v11 = SUB168(v8,8);
  v2 = SUB168(v8,0);
  v12._0_16_ = dat_1073976a0;
  v13._0_16_ = dat_107801830;
  v14 = 0x10;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs8hsSsqM5tuH_9delta_app12mcp_settings14McpPickerMatchEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2x_6filter6FilterINtNtNtB2B_5array4iter8IntoIterNtB13_11McpProviderKj11_ENCNvB13_24mcp_provider_suggestions0ENcNtB11_8Provider0EE9from_iterB15_(&mut v1,&mut v2);
  if (v10 != 0 || (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(a1,a2),8) == 0)) {
    *a0 = v1;
    a0[1] = v9;
    a0[2] = v10;
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
  if v3 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v8 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(a1,a2);
  v6 = SUB168(v8,8);
  v4 = SUB168(v8,0);
  if 0 <= v6 {
    /* kuna: unstructured goto to label_100ad7b8c */ panic!("kuna: unstructured goto to label_100ad7b8c");
  }
  v7 = 0;
  loop {
    v4 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v7,v6) as *mut ();
// label_100ad7b8c:
    if v6 == 0 {
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = 1;
    v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v6,1) as *mut ();
    if v5 != core::ptr::null_mut__ {
      memcpy(v5,v4,v6);
// label_100ad7bc4:
      *v3 = v6;
      v3[1] = v5 as u64;
      v3[2] = v6;
      *a0 = 1;
      a0[1] = v3 as i64;
      a0[2] = 1;
      if v1 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v1 * 0x18,8);
      return;
    }
  }
  v5 = 0x1 as *mut ();
  /* kuna: unstructured goto to label_100ad7bc4 */ panic!("kuna: unstructured goto to label_100ad7bc4");
}
