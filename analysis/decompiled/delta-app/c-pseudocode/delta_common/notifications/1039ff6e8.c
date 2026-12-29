// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::notifications::Notifications>::mark_notifications_read
// Address: 0x1039ff6e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs2_NtCs5yj3heXl1W2_12delta_common13notificationsNtB5_13Notifications23mark_notifications_read(struct_166 *a0,void *a1,long *a2,unsigned long *a3)
{
  unsigned long v1; // d0 | stack - 0x268
  char v2 [272]; // stack - 0x200
  long v3; // q0 | tmp_ldxn | x27 | x8
  long v4; // q0 | tmp_ldxn | x8
  struct_165 *v5; // x0 | x24
  unsigned long *v6; // x0
  unsigned long *v7; // x0 | x21
  long v8; // x25
  long *v9; // x25
  long *v10; // x0 | x22 | x26
  unsigned long v11; // x26
  long v12; // x28
  long v13; // d1
  long v14; // q1
  long v15; // d8
  char v16 [12]; // w1:x0
  unsigned long v17; // q0 | stack - 0x260
  unsigned long v18; // d1 | stack - 0x258
  unsigned long v19; // q1 | stack - 0x250
  char v20 [16]; // q1 | stack - 0x248
  char v21 [16]; // q0 | stack - 0x238
  unsigned long v22; // d0 | stack - 0x228
  unsigned long v23; // q0 | stack - 0x220
  unsigned long v24; // d1 | stack - 0x218
  unsigned long v25; // q1 | stack - 0x210
  unsigned long v26; // stack - 0x208 | x8
  unsigned long v27; // d0 | stack - 0x268 | stack - 0xf0
  unsigned long v28; // q0 | stack - 0x260 | stack - 0xe8
  unsigned long v29; // d1 | stack - 0x258 | stack - 0xe0
  unsigned long v30; // q1 | stack - 0x250 | stack - 0xd8
  char v31 [16]; // q1 | stack - 0x248 | stack - 0xd0
  char v32 [16]; // q0 | stack - 0x238 | stack - 0xc0
  unsigned long v33; // d0 | stack - 0x228 | stack - 0xb0
  unsigned long v34; // q0 | stack - 0x220 | stack - 0xa8
  unsigned long v35; // d1 | stack - 0x218 | stack - 0xa0
  unsigned long v36; // q1 | stack - 0x210 | stack - 0x98
  unsigned long v37; // stack - 0x208 | stack - 0x90 | x8
  
  if (!(((unsigned char *)a1)[0xb8] & 1)) {
    a0->field_0x0 = 1;
    a0->field_0x8 = NULL;
    if (*a2)
      return;
    if (!a2[1])
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[2],a2[1] << 4,0x10); // tail-call
    return;
  }
  v8 = ((long *)a1)[0x16];
  v10 = ((long **)a1)[0xc];
  v3 = *v10;
  *v10 = v3 + 1;
  if (v3 < 0) {
    (*(void *)SoftwareBreakpoint(1,0x1039ff948))(); // jump-as-call, return-dupe
    return;
  }
  v12 = ((long *)a1)[0xd];
  v15 = a3[1];
  v3 = a3[2];
  if ((v3 != -1) && (v4 = *(long *)(v3 + 8), *(long *)(v3 + 8) = v4 + 1, v4 < 0)) {
    (*(void *)SoftwareBreakpoint(1,0x1039ff948))();
    return;
  }
  v7 = (unsigned long *)*a3;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&v1,v7,0x10975a838);
  v33 = v22;
  v34 = v23;
  v35 = v24;
  v36 = v25;
  v37 = v26;
  v27 = v1;
  v28 = v17;
  v29 = v18;
  v30 = v19;
  memcpy(&v31,&v20,0x10);
  memcpy(&v32,&v21,0x10);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = (struct_165 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1e0,0x10);
  if (v5) { // branch-flip
    v4 = a2[1];
    v13 = a2[2];
    v14 = a2[3];
    v5->field_0x0 = *a2;
    v5->field_0x8 = v4;
    v5->field_0x10 = v13;
    v5->field_0x18 = v14;
    v5->field_0x20 = v10;
    v5->field_0x28 = v12;
    v5->field_0x30 = v8;
    v5->field_0x40 = v15;
    v5->field_0x48 = v3;
    v3 = a3[4];
    v5->field_0x50 = a3[3];
    v5->field_0x58 = v3;
    memcpy(v5->field_0x60,v2,0x178);
    v5->field_0x1d8 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (!v10) goto label_1039ff92c;
    *v10 = (long)v5;
    v10[1] = 0x109759c58;
    v9 = (long *)v7[0x55];
    v3 = *v9;
    *v9 = v3 + 1;
    if (v3 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x1039ff948))();
      return;
    }
    v11 = v7[0x56];
    v16 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
    if (!v7)
      __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    *v7 = 0x109756538;
    v7[1] = 0x111;
    v7[2] = 0;
    *(char *)&v7[4] = 0;
    v7[5] = 0x10975a838;
    v7[6] = SUB128(v16,0);
    *(int *)&v7[7] = SUB124(v16,8);
    v7[8] = (unsigned long)v9;
    v7[9] = v11;
    v6 = (unsigned long *)(*dat_1099fced8)();
    a2 = v10;
    if (*(unsigned char *)&v6[1] & 1) goto label_1039ff888;
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x1e0);
label_1039ff92c:
    v6 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  v6 = (unsigned long *)__RINvMs0_NtNtNtNtCs82bWklYMk3w_3std3sys12thread_local6native4lazyINtB6_7StorageNtNtNtBe_6thread2id8ThreadIdzE16get_or_init_slowNvNvNvNvNtCshe69um9x0vu_9scheduler8executor32spawn_local_with_source_location9thread_id2ID27___rust_std_internal_init_fnECs5yj3heXl1W2_12delta_common(v6,0);
label_1039ff888:
  v7[10] = *v6;
  v7[0xb] = (unsigned long)a2;
  v7[0xc] = 0x109759c18;
  v7[0xd] = 0x10975a838;
  __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMNtCshe69um9x0vu_9scheduler8executorNtBM_13LocalExecutor8schedule0NtBO_12RunnableMetaECs5yj3heXl1W2_12delta_common(v7,0);
  a0->field_0x0 = 2;
  a0->field_0x8 = v7;
  return;
}
