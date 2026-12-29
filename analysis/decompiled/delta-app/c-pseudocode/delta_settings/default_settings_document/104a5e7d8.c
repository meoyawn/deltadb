// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::default_settings_document
// Address: 0x104a5e7d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings25default_settings_document(unsigned long *a0)
{
  long v1; // q1 | stack - 0x140 | x0
  unsigned long v2; // stack - 0xe8
  char v3 [8]; // stack - 0x80
  unsigned long v4; // d1 | stack - 0x178
  unsigned long v5; // d0 | stack - 0x130 | stack - 0xe8
  char v6 [16]; // q0 | ram 0x10774e700 | stack - 0xd0
  struct_12 *v7; // x0 | x20
  unsigned long v8; // x0
  unsigned __int128 v9; // x1:x0
  unsigned long v10; // q1 | stack - 0x170
  unsigned long v11; // d0 | stack - 0x168
  char v12 [16]; // d0 | q0 | ram 0x109874ff8 | stack - 0x160
  char v13 [16]; // d1 | q0 | q1 | ram 0x109875008 | stack - 0x150
  long v14; // stack - 0x138 | x1 | x8
  unsigned int *v15; // q0 | stack - 0x128 | stack - 0xe0
  unsigned long v16; // d1 | stack - 0x120 | stack - 0x68 | stack - 0xd8 | x8
  unsigned long v17; // q1 | stack - 0x118 | stack - 0x60
  char v18 [16]; // q0 | stack - 0x110 | stack - 0x58
  char v19 [16]; // q1 | stack - 0x100 | stack - 0x48
  unsigned long v20; // stack - 0x38 | stack - 0xf0 | x8
  unsigned int *v21; // stack - 0xe0 | x0
  unsigned long v22; // stack - 0xd8 | x8
  unsigned long v23; // stack - 0xc0
  long v24; // d0 | stack - 0x130 | stack - 0x78 | x8
  unsigned long v25; // d1 | stack - 0x68
  unsigned long v26; // q1 | stack - 0x60
  char v27 [16]; // q0 | stack - 0x58
  char v28 [16]; // q1 | stack - 0x48
  unsigned long v29; // stack - 0x38 | x8
  
  v7 = (struct_12 *)(*dat_1099fcff8)();
  if (v7->field_0x10 != '\x01') { // branch-flip
    v9 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v14 = SUB168(v9,8);
    v1 = SUB168(v9,0);
    v7->field_0x8 = v14;
    v7->field_0x10 = 1;
  }
  else {
    v1 = v7->field_0x0;
    v14 = v7->field_0x8;
  }
  v7->field_0x0 = v1 + 1;
  v4 = 0;
  v10 = 8;
  v11 = 0;
  memcpy(&v12,&dat_109874ff8,0x10);
  memcpy(&v13,&dat_109875008,0x10);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v21 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1);
  if (v21) {
    *(unsigned int *)((long)v21 + 3) = 0x6e6f6973;
    *v21 = 0x73726576;
    v2 = 7;
    v22 = 7;
    memcpy(&v6,&dat_10774e700,0x10);
    v23 = 1;
    v8 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&v1,&v2);
    v5 = v2;
    v15 = v21;
    v16 = v22;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCse8sEpx4w0MC_14delta_settings(v3,&v4,v8,&v5,v6);
    v16 = v25;
    v17 = v26;
    memcpy(&v18,&v27,0x10);
    memcpy(&v19,&v28,0x10);
    v20 = v29;
    if (v24 != -1)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&v5);
    a0[4] = *(unsigned long *)&v12[8];
    a0[5] = *(unsigned long *)v13;
    a0[6] = *(unsigned long *)&v13[8];
    a0[7] = v1;
    a0[8] = v14;
    *a0 = v4;
    a0[1] = v10;
    a0[2] = v11;
    a0[3] = *(unsigned long *)v12;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,7); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
