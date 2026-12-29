// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::thread_name
// Address: 0x10192633c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsltTK35yF6pL_14delta_headless11thread_name(unsigned long *a0,long a1,long *a2) // return-dupe
{
  long *v1; // stack - 0xa0 | x0 | x20 | x21 | x8 | x9
  long v2; // stack - 0x58 | x1 | x8
  long v3; // stack - 0x90 | x0 | x10 | x20
  long *v4; // stack - 0xa0 | x0 | x21
  unsigned long v5; // x0
  unsigned long *v6; // x0
  void *v7; // x0 | x23
  long v8; // x1
  long v9; // x1 | x10 | x8
  unsigned long v10; // x1 | x20
  unsigned long v11; // x22
  unsigned __int128 v12; // x1:x0
  void *v13; // stack - 0x98 | x8 | x9
  long *v14; // stack - 0x78 | stack - 0x88 | stack - 0x98 | x1
  unsigned long v15; // stack - 0x80
  long *v16; // stack - 0x78 | stack - 0x88 | stack - 0x98 | x1
  unsigned long v17; // stack - 0x70
  char v18; // stack - 0x68
  unsigned short v19; // stack - 0x60
  unsigned long v20; // stack - 0x50
  long v21; // stack - 0x48 | x8
  
  v1 = NULL;
  v15 = 0;
  v17 = 0xa0000000a;
  v18 = 1;
  v19 = 0;
  v13 = (void *)a2;
  v3 = a1;
  v14 = a2;
  v16 = a2;
  __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&v2,&v3);
  if (v2 != 1) { // branch-flip
    if ((v19 & 0x100) || ((!(v19 & 1) && (v13 == (void *)v1)))) {
      v9 = 0;
      a1 = 1;
      goto label_101926400;
    }
    v8 = (long)v13 - (long)v1;
    a1 = v3;
  }
  else {
    v8 = v21 - (long)v1;
  }
  a1 += (long)v1;
  v9 = v8;
  if (((v8) && (*(char *)(a1 + v8 + -1) == '\n')) && (v9 = v8 + -1, v9)) {
    if (*(char *)(a1 + v8 + -2) == '\r')
      v9 = v8 + -2;
  }
label_101926400:
  v12 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsltTK35yF6pL_14delta_headless(a1,v9);
  v10 = SUB168(v12,8);
  v4 = SUB168(v12,0);
  if (v10) {
    if (0x20 <= v10) // branch-flip
      v5 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count14do_count_chars();
    else {
      v5 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count23char_count_general_case(v4,v10);
    }
    if (0x3d <= v5) {
      v13 = (long)((long)v4 + v10);
      v3 = 0x3c;
      v1 = v4;
      __RINvXs5_NtCshxvaOLs88l5_5alloc6stringNtB6_6StringINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorcE9from_iterINtNtNtBS_8adapters4take4TakeNtNtNtBU_3str4iter5CharsEECsltTK35yF6pL_14delta_headless(&v2,&v1);
      v13 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v1 = &v2;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10935a952,&v1);
      if (!v2)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v2,1);
      return;
    }
    if (0 <= (long)v10) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = 1;
      v7 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10,1);
      if (v7) {
        memcpy(v7,v4,v10);
        *a0 = v10;
        a0[1] = (unsigned long)v7;
        a0[2] = v10;
        return;
      }
    }
    else {
      v11 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v11,v10);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1);
  if (v6) {
    *(unsigned int *)&v6[1] = 0x6e757220;
    *v6 = dat_107dbb179;
    *a0 = 0xc;
    a0[1] = (unsigned long)v6;
    a0[2] = 0xc;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
