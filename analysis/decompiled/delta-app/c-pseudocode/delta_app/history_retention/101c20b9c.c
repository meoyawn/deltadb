// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::history_retention::quote_identifier
// Address: 0x101c20b9c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsf6Ugp14WWaS_9delta_app17history_retention16quote_identifier(unsigned long a0,long a1,unsigned long a2) // return-dupe
{
  void *v1; // stack - 0x70 | x27
  char *v2; // stack - 0x78 | x8 | x9
  char v3 [16]; // d0 | q0 | stack - 0x98 | stack - 0xa8 | stack - 0xb0 | stack - 0xc0 | stack - 0xc8 | x1 | x2 | x20 | x21 | x23 | x8
  unsigned long v4; // stack - 0x98 | stack - 0xa8 | stack - 0xc8 | x2 | x20 | x23 | x8
  unsigned long v5; // stack - 0x68 | stack - 0x98 | stack - 0xa8 | stack - 0xc8 | x2 | x20 | x23 | x24 | x26 | x8
  unsigned long v6; // x22
  long v7; // stack - 0xb8 | x22
  unsigned long v8; // x23
  unsigned long v9; // stack - 0x68 | x24 | x26
  unsigned __int128 v10; // x1:x0
  long v11; // stack - 0xc0 | x0 | x8
  long v12; // stack - 0xb8 | x1 | x22
  long v13; // stack - 0xa0 | x8
  unsigned long v14; // stack - 0x98 | stack - 0xa8 | stack - 0xc8 | x2 | x20 | x23 | x8
  unsigned long v15; // stack - 0x90
  char v16; // stack - 0x88
  void *v17; // stack - 0x70 | x27
  unsigned long v18; // stack - 0x68 | x24 | x26
  
  if (0 <= (long)a2) goto label_101c20bd4;
  v6 = 0;
  do {
    v10 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v6,a2);
    a1 = SUB168(v10,8);
    a0 = SUB168(v10,0);
label_101c20bd4:
    if (!a2) {
      v11 = 1;
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = 1;
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
  } while (!v11);
  v12 = 0;
  *(unsigned long *)&v3[8] = a2;
  *(unsigned long *)v3 = a1;
  v13 = 0;
  v15 = 0x2200000022;
  v16 = 1;
  v4 = a2;
  v14 = a2;
  __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&v2,v3);
  v7 = 0;
  v9 = 0;
  v5 = a2;
  if (v2 == (char *)0x1) {
    v7 = 0;
    v5 = 0;
    do {
      v9 = v18;
      v1 = v17;
      v8 = (long)v17 - v5;
      if (v8 <= v4 - v7) { // branch-flip
        if (v17 != (void *)v5) goto label_101c20d6c;
label_101c20d04:
        v12 = v7 + v8;
        v5 = v4 - v12;
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&v4,v7,(long)v17 - v5,1,1);
        v7 = v12;
        if (v1 == (void *)v5) goto label_101c20d04;
label_101c20d6c:
        memcpy((void *)(v11 + v7),(void *)(a1 + v5),v8);
        v12 = v7 + v8;
        v5 = v4 - v12;
      }
      if (v5 < 2)
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&v4,v12,2,1,1);
      *(unsigned short *)(v11 + v12) = 0x2222;
      v7 = v12 + 2;
      v12 = v7;
      __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&v2,v3);
      v5 = v9;
    } while ((unsigned long)v2 & 1);
    v5 = a2 - v9;
    if (v4 - v7 < v5) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&v4,v7,a2 - v9,1,1);
      v7 = v12;
    }
  }
  if (a2 != v9)
    memcpy((void *)(v11 + v7),(void *)(a1 + v9),v5);
  v13 = v7 + v5;
  *(unsigned long *)v3 = v4;
  *(long *)&v3[8] = v11;
  v2 = v3;
  v17 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x109381c5b,&v2);
  if (!*(unsigned long *)v3)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v3[8],*(unsigned long *)v3,1);
  return;
}
