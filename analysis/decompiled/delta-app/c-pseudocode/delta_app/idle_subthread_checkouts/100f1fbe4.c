// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::idle_subthread_checkouts::maintain
// Address: 0x100f1fbe4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app24idle_subthread_checkouts8maintain(unsigned long a0,unsigned long a1,unsigned long a2,unsigned int *a3,void *a4)
{
  unsigned int v1; // w24
  unsigned int v2; // w25
  char v3 [16]; // q1 | stack - 0x21a8 | x1:x0
  unsigned long v4; // d0 | stack - 0x2250
  char v5 [16]; // d0 | q0 | ram 0x10780dc80 | stack - 0x21c0
  char v6 [16]; // q0 | stack - 0x2228
  long v7; // tmp_ldxn | x8
  char (*v8)[16]; // x0 | x23
  unsigned long *v9; // x0
  struct_33 *v10; // x0 | x28
  struct_34 *v11; // x0
  long *v12; // stack - 0x21c0 | x28
  char v13 [16]; // d0 | q0 | x1:x0
  unsigned long v14; // q0 | stack - 0x2248
  unsigned long v15; // d1 | stack - 0x2240
  unsigned long v16; // q1 | stack - 0x2238
  char v17 [16]; // q2 | stack - 0x2218
  char v18 [16]; // q1 | stack - 0x2208
  unsigned long v19; // d0 | stack - 0x21f8
  unsigned long v20; // q0 | stack - 0x21f0
  unsigned long v21; // d0 | stack - 0x21e8
  unsigned long v22; // q0 | stack - 0x21e0
  unsigned long v23; // d2 | stack - 0x21d8
  unsigned long v24; // q2 | stack - 0x21d0
  unsigned long v25; // stack - 0x21c8 | x8
  unsigned long *v26; // stack - 0x21b0 | x0
  unsigned long v27; // stack - 0x21a8
  unsigned long v28; // stack - 0x2060
  unsigned long v29; // stack - 0x1060
  char v30 [16]; // q0 | stack - 0x2228 | stack - 0xd0
  char v31 [16]; // q2 | stack - 0x2218 | stack - 0xc0
  char v32 [16]; // q1 | stack - 0x2208 | stack - 0xb0
  unsigned long v33; // d0 | stack - 0x21f8 | stack - 0xa0
  unsigned long v34; // q0 | stack - 0x21f0 | stack - 0x98
  unsigned long v35; // d0 | stack - 0x21e8 | stack - 0x90
  unsigned long v36; // q0 | stack - 0x21e0 | stack - 0x88
  unsigned long v37; // d2 | stack - 0x21d8 | stack - 0x80
  unsigned long v38; // q2 | stack - 0x21d0 | stack - 0x78
  unsigned long v39; // stack - 0x21c8 | stack - 0x70 | x8
  
  v29 = 0;
  v28 = 0;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v8 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8);
  if (v8) { // branch-flip
    *(unsigned long *)&v13[8] = 1;
    *(unsigned long *)v13 = 1;
    *v8 = *(unsigned __int128 *)v13;
    *(unsigned long *)v8[1] = 0;
    *(unsigned long *)&v8[1][8] = 0;
    *(unsigned long *)v8[3] = 0;
    *(unsigned long *)&v8[3][8] = 0;
    *(unsigned long *)&v8[2][8] = 0;
    v8[4][0] = 0;
    v7 = *(long *)*v8;
    *(long *)*v8 = v7 + 1;
    if (v7 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x100f1fe60))(); // jump-as-call, return-dupe
      return;
    }
    v1 = *a3;
    v2 = a3[1];
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v5,a3);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
    if (!v9) goto label_100f1fe38;
    *(unsigned long *)&v3[8] = v27;
    *(unsigned long *)v3 = (unsigned long)v26;
    *v9 = *(unsigned long *)v5;
    v9[1] = *(unsigned long *)&v5[8];
    *(char (*)[16])&v9[2] = *(unsigned __int128 *)v3;
    v9[4] = (unsigned long)v8;
    memcpy(&v5,&dat_10780dc80,0x10);
    v26 = v9;
    v27 = 0x1095573f0;
    *(unsigned __int128 *)v13 = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App16new_subscription(a4,v1,v2,v5);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v4,a3);
    v7 = *((long **)a4)[0x4f];
    *((long **)a4)[0x4f] = v7 + 1;
    if (v7 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x100f1fe60))();
      return;
    }
    v12 = *(long **)*(char (*)[16])((long)a4 + 0x278);
    *(unsigned __int128 *)v5 = *(char (*)[16])((long)a4 + 0x278);
    *(unsigned __int128 *)v3 = (**(void **)(((long *)a4)[0x50] + 0x48))((long)v12 + (*(long *)(((long *)a4)[0x50] + 0x10) - 1U & 0xfffffffffffffff0U) + 0x10);
    v7 = *v12;
    *v12 = v7 + -1;
    LORelease();
    if (v7 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(v5);
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v6,a4,0x109568ef0);
    v33 = v19;
    v34 = v20;
    v35 = v21;
    v36 = v22;
    v37 = v23;
    v38 = v24;
    v39 = v25;
    memcpy(&v30,&v6,0x10);
    memcpy(&v31,&v17,0x10);
    memcpy(&v32,&v18,0x10);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = (struct_33 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x21c0,0x10);
    if (!v10) goto label_100f1fe44;
    v10->field_0x0 = a2;
    v10->field_0x8 = v8;
    v10->field_0x10 = 0;
    v10->field_0x18 = SUB168(*(unsigned __int128 *)v3,0);
    v10->field_0x20 = SUB168(*(unsigned __int128 *)v3,8);
    v10->field_0x28 = a1;
    v10->field_0x30 = v4;
    v10->field_0x38 = v14;
    v10->field_0x40 = v15;
    v10->field_0x48 = v16;
    v10->field_0x50 = SUB168(*(unsigned __int128 *)v13,0);
    v10->field_0x58 = SUB168(*(unsigned __int128 *)v13,8);
    memcpy(v10->field_0x60,v5,0x2158);
    v10->field_0x21b8 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = (struct_34 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (v11) {
      v11->field_0x0 = (unsigned long *)v10;
      v11->field_0x8 = 0x109561820;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(a0,(long)a4 + 0x298,v11,0x109561270,0x109568ef0);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
label_100f1fe38:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
label_100f1fe44:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x21c0);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  (*(void *)SoftwareBreakpoint(1,0x100f1fe60))();
  return;
}
