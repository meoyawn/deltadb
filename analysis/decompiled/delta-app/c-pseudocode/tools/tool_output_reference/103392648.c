// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::tool_output_reference::ToolOutputReference>::parse
// Address: 0x103392648; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCsjRfj4QlNGuc_5tools21tool_output_referenceNtB2_19ToolOutputReference5parse(struct_132 *a0,char *a1,unsigned long a2) // return-dupe x2
{
  char v1 [16]; // d0 | q0 | stack - 0x100 | stack - 0xb8 | stack - 0xc0 | stack - 0xc7
  char *v2; // stack - 0x110 | stack - 0x80 | x0 | x21
  unsigned long v3; // stack - 0xd0 | x24 | x8
  char *v4; // sp | stack - 0x80
  char v5 [32]; // stack - 0xa0
  void *v6; // x0 | x22
  char *v7; // stack - 0x110 | stack - 0x80 | x0 | x21 | x22
  unsigned long v8; // x23
  unsigned long v9; // stack - 0xd0 | x24
  char v10; // stack - 0xc8 | w25
  unsigned long v11; // stack - 0x108 | stack - 0x68 | stack - 0x78 | x1 | x20
  unsigned long v12; // d1 | stack - 0xb7 | stack - 0xf0
  undefined7 v13; // stack - 0xaf | stack - 0xe8
  char v14; // stack - 0xa8 | stack - 0xe1
  undefined7 v15; // stack - 0xa7 | stack - 0xe0
  char v16; // stack - 0xc8 | w25
  undefined7 v17; // stack - 0xc7
  long v18; // stack - 0xc0 | x8
  char v19; // stack - 0xb8
  unsigned long v20; // d1 | stack - 0xb7 | stack - 0xf0
  undefined7 v21; // stack - 0xaf | stack - 0xe8
  char v22; // stack - 0xa8 | stack - 0xe1
  undefined7 v23; // stack - 0xa7 | stack - 0xe0
  void *v24; // stack - 0x78
  unsigned long v25; // stack - 0x70
  unsigned long v26; // stack - 0x108 | stack - 0x68 | stack - 0x78 | x1 | x20
  unsigned long v27; // stack - 0x60
  char v28; // stack - 0x58
  
  v25 = 0;
  v28 = 1;
  v27 = 0x2f0000002f;
  v2 = a1;
  v11 = a2;
  v4 = (char **)a1;
  v24 = (void *)a2;
  v26 = a2;
  __RNvXs0_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_12CharSearcherNtB5_15ReverseSearcher15next_match_back(&v3,&v4);
  if (v3 != 1) { // branch-flip
    if (!a2) goto label_10339273c;
    v7 = a1;
    v10 = '\x02';
label_103392760:
    if (0 <= (long)a2) goto label_1033926f4;
label_103392774:
    v8 = 0;
  }
  else {
    a2 -= v18;
    if (!a2) {
label_10339273c:
      v24 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCsjRfj4QlNGuc_5tools;
      v4 = &v2;
      v6 = (void *)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093ab642,&v4);
      a0->field_0x0 = 0xffffffffffffffff;
      a0->field_0x8 = v6;
      return;
    }
    v7 = &a1[v18];
    if (CONCAT71(v17,v16)) {
      __RNvXs5_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&v3,a1,CONCAT71(v17,v16));
      if (v16 == '\x02') goto label_10339273c;
      *(unsigned long *)&v1[7] = v18;
      memcpy(&v1,&v17,7);
      v1[0xf] = v19;
      v9 = v3;
      v12 = v20;
      v13 = v21;
      v14 = v22;
      v15 = v23;
      v10 = v16;
      goto label_103392760;
    }
    v10 = '\x02';
    if ((long)a2 <= -1) goto label_103392774;
label_1033926f4:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = 1;
    v6 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
    if (v6) {
      memcpy(v6,v7,a2);
      *(unsigned long *)a0->field_0x21 = *(unsigned long *)v1;
      *(unsigned long *)&a0->field_0x21[8] = *(unsigned long *)&v1[8];
      *(unsigned long *)&a0->field_0x21[0x10] = v12;
      *(unsigned long *)&a0->field_0x21[0x18] = CONCAT17(v14,v13);
      a0->field_0x40 = CONCAT71(v15,v14);
      a0->field_0x0 = a2;
      a0->field_0x8 = v6;
      a0->field_0x10 = a2;
      a0->field_0x18 = v9;
      a0->field_0x20 = v10;
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v8,a2);
label_10339273c:
  v24 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCsjRfj4QlNGuc_5tools;
  v4 = &v2;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,0x1093a804c,&v4);
  v4 = (char **)0xffffffffffffffff;
  v6 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECsjRfj4QlNGuc_5tools(v5,&v4);
  a0->field_0x0 = 0xffffffffffffffff;
  a0->field_0x8 = v6;
  return;
}
