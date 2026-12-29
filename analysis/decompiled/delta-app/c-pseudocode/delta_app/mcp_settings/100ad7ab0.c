// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::mcp_settings::mcp_picker_matches
// Address: 0x100ad7ab0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app12mcp_settings18mcp_picker_matches(long *a0,unsigned long a1,unsigned long a2) // return-dupe
{
  long v1; // d0 | stack - 0x90 | x8
  unsigned long v2; // stack - 0x78 | x0
  unsigned long *v3; // x0 | x22
  void *v4; // x0 | x23
  void *v5; // x0 | x21
  long v6; // x1 | x20
  unsigned long v7; // x24
  unsigned __int128 v8; // x1:x0
  long v9; // q0 | stack - 0x88
  long v10; // stack - 0x80 | x8
  unsigned long v11; // stack - 0x70 | x1
  char v12 [16]; // q0 | ram 0x1073976a0 | stack - 0x68
  char v13 [16]; // q1 | ram 0x107801830 | stack - 0x58
  char v14; // stack - 0x48
  
  v8 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(a1,a2);
  v11 = SUB168(v8,8);
  v2 = SUB168(v8,0);
  memcpy(&v12,&dat_1073976a0,0x10);
  memcpy(&v13,&dat_107801830,0x10);
  v14 = 0x10;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs8hsSsqM5tuH_9delta_app12mcp_settings14McpPickerMatchEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2x_6filter6FilterINtNtNtB2B_5array4iter8IntoIterNtB13_11McpProviderKj11_ENCNvB13_24mcp_provider_suggestions0ENcNtB11_8Provider0EE9from_iterB15_(&v1,&v2);
  if ((v10) || (!SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(a1,a2),8))) {
    *a0 = v1;
    a0[1] = v9;
    a0[2] = v10;
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
  if (!v3)
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v8 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(a1,a2);
  v6 = SUB168(v8,8);
  v4 = SUB168(v8,0);
  if (0 <= v6) goto label_100ad7b8c;
  v7 = 0;
  while( true ) {
    v4 = (void *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v7,v6);
label_100ad7b8c:
    if (!v6) break;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = 1;
    v5 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v6,1);
    if (v5) {
      memcpy(v5,v4,v6);
label_100ad7bc4:
      *v3 = v6;
      v3[1] = (unsigned long)v5;
      v3[2] = v6;
      *a0 = 1;
      a0[1] = (long)v3;
      a0[2] = 1;
      if (!v1)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v1 * 0x18,8);
      return;
    }
  }
  v5 = (void *)0x1;
  goto label_100ad7bc4;
}
