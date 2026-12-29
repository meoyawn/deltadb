// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::bm25::Bm25Search>::new
// Address: 0x1038c5724; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4_10Bm25Search3new(unsigned long a0,long a1,unsigned long a2,unsigned long a3,unsigned long a4)
{
  unsigned long v1; // tmp
  int v2; // tmp
  undefined8 v3; // stack - 0xd8 | x22
  char v4 [16]; // q0 | ram 0x1097097e8 | stack - 0xe0 | x22 | x24 | x25 | x9
  unsigned long v5; // stack - 0xd0 | stack - 0xf8 | x11
  char *v6; // stack - 0xa8 | x8
  long *v7; // x0 | x24
  long *v8; // x25
  long *v9; // x25
  unsigned long v10; // x27
  long v11; // d0 | stack - 0xc8 | x1 | x23
  long v12; // d0
  unsigned __int128 v13; // x1:x0
  long v14; // stack - 0xd8 | stack - 0xe0 | stack - 0xf0 | x10
  long v15; // stack - 0xe8 | x8
  char v16 [16]; // q1 | ram 0x1097097f8 | stack - 0xc8 | stack - 0xd0 | stack - 0xf8 | x11 | x23 | x8
  long v17; // stack - 0xc0 | x0 | x8
  long v18; // stack - 0xb8 | x1 | x9
  unsigned long v19; // stack - 0xa0
  long v20; // stack - 0x88 | stack - 0x98 | x1 | x23
  long v21; // stack - 0x80 | stack - 0x90 | x0 | x22
  long v22; // stack - 0x88 | stack - 0x98 | x1 | x23
  long v23; // stack - 0x80 | stack - 0x90 | x0 | x22
  long v24; // stack - 0x78 | x8
  unsigned long v25; // stack - 0x70
  unsigned short v26; // stack - 0x68
  
  v13 = (*dat_1099fcff8)();
  v20 = SUB168(v13,8);
  v7 = SUB168(v13,0);
  if (*(char *)&v7[2] != '\x01') { // branch-flip
    v13 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v18 = SUB168(v13,8);
    v17 = SUB168(v13,0);
    v7[1] = v18;
    *(char *)&v7[2] = 1;
  }
  else {
    v17 = *v7;
    v18 = v7[1];
  }
  *v7 = v17 + 1;
  memcpy(&v4,&dat_1097097e8,0x10);
  memcpy(&v16,&dat_1097097f8,0x10);
  v24 = a1 + v20;
  v25 = 0;
  v26 = 1;
  v6 = v4;
  v19 = 0;
  v21 = a1;
  v22 = v20;
  v23 = a1;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB1W_3map3MapIB1S_INtNtNtB20_3str4iter5SplitNCNvNtCs5yj3heXl1W2_12delta_common4bm255words0ENCB3z_s_0ENvMs3_NtB6_3stre12to_lowercaseENCNvB3B_13unique_tokens0EE9from_iterB3D_(&v5,&v6);
  v3 = *(unsigned long *)&v4[8];
  if (*(unsigned long *)&v4[8]) {
    if (*(unsigned long *)&v16[8]) {
      v8 = (long *)(*(unsigned long *)v4 + 8);
      v11 = *(long *)*(unsigned long *)v4;
      v10 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080;
      v7 = (long *)*(unsigned long *)v4;
      v11 = *(unsigned long *)&v16[8];
      do {
        while (!v10) {
          v9 = &v8[1];
          v12 = *v8;
          v7 = &v7[-0x18];
          v10 = CONCAT17(-(0 <= v12),CONCAT16(-('\0' <= (char)((unsigned long)v12 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v12 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v12 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v12 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v12 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v12 >> 8)),-('\0' <= (char)v12)))))))) & 0x8080808080808080;
          v8 = v9;
        }
        v1 = (v10 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v10 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v2 = (unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3;
        if (v7[-v2 * 3L + -3])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7[-v2 * 3L + -2],v7[-v2 * 3L + -3],1);
        v10 = v10 - 1 & v10;
        v11 -= 1;
      } while (v11);
    }
    v11 = v3 * 0x19 + 0x21;
    if (v11)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v4 + v3 * -0x18 + -0x18,v11,8);
  }
  *(unsigned long *)&v16[8] = v14 + v15 * 0x18;
  *(unsigned long *)v16 = v5;
  __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringfEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB15_fEE9from_iterINtNtNtB1Q_8adapters3map3MapINtNtNtB19_3vec9into_iter8IntoIterB15_ENCNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4d_10Bm25Search3new0EEB4f_(&v6,v4);
  __RNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4_10Bm25Search16from_query_terms(a0,&v6,a3,a4);
  return;
}
