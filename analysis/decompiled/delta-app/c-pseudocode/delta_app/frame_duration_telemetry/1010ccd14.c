// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::frame_duration_telemetry::start
// Address: 0x1010ccd14; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app24frame_duration_telemetry5start(unsigned long *a0) // return-dupe x2
{
  unsigned long v1; // d0 | stack - 0xa8
  long v2; // tmp_ldxn | x8
  struct_28 *v3; // x0 | x22
  unsigned long *v4; // x0 | x1 | x19 | x20
  unsigned long *v5; // x0
  unsigned long *v6; // x0 | x20
  long *v7; // d0 | x8
  char v8 [16]; // q0 | stack - 0xc0 | x1:x0
  char v9 [12]; // w1:x0
  unsigned long v10; // q0 | stack - 0xa0
  unsigned long v11; // d1 | stack - 0x98
  unsigned long v12; // q1 | stack - 0x90
  char v13 [16]; // q1 | stack - 0x88
  char v14 [16]; // q0 | stack - 0x78
  unsigned long v15; // d0 | stack - 0x68
  unsigned long v16; // q0 | stack - 0x60
  unsigned long v17; // d1 | stack - 0x58
  unsigned long v18; // q1 | stack - 0x50
  unsigned long v19; // stack - 0x48 | x8
  
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&v1,a0,0x10957d118);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = (struct_28 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x98,8);
  if (v3) { // branch-flip
    v3->field_0x40 = v15;
    v3->field_0x48 = v16;
    v3->field_0x50 = v17;
    v3->field_0x58 = v18;
    v3->field_0x60 = v19;
    v3->field_0x0 = v1;
    v3->field_0x8 = v10;
    v3->field_0x10 = v11;
    v3->field_0x18 = v12;
    *(char (*)[16])v3->field_0x20 = *(unsigned __int128 *)v13;
    *(char (*)[16])&v3->field_0x20[0x10] = *(unsigned __int128 *)v14;
    v3->field_0x90 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (!v4) goto label_1010ccea8;
    *v4 = (unsigned long)v3;
    v4[1] = 0x109570260;
    v8 = *(char (*)[16])&a0[0x55];
    v7 = SUB168(v8,0);
    v2 = *v7;
    *v7 = v2 + 1;
    if (v2 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x1010ccec4))(); // jump-as-call
      return;
    }
    v9 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    a0 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
    if (!a0)
      __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    *a0 = (unsigned long)s_109525388;
    a0[1] = 0x111;
    a0[2] = 0;
    *(char *)&a0[4] = 0;
    a0[5] = 0x10957d118;
    a0[6] = SUB128(v9,0);
    *(int *)&a0[7] = SUB124(v9,8);
    *(char (*)[16])&a0[8] = v8;
    v5 = (unsigned long *)(*dat_1099fced8)();
    v6 = v4;
    if (*(unsigned char *)&v5[1] & 1) goto label_1010cce30;
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x98);
label_1010ccea8:
    v5 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  v5 = (unsigned long *)__RINvMs0_NtNtNtNtCs82bWklYMk3w_3std3sys12thread_local6native4lazyINtB6_7StorageNtNtNtBe_6thread2id8ThreadIdzE16get_or_init_slowNvNvNvNvNtCshe69um9x0vu_9scheduler8executor32spawn_local_with_source_location9thread_id2ID27___rust_std_internal_init_fnECs8hsSsqM5tuH_9delta_app(v5,0);
label_1010cce30:
  a0[10] = *v5;
  a0[0xb] = (unsigned long)v6;
  a0[0xc] = 0x109570280;
  a0[0xd] = 0x10957d118;
  __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMNtCshe69um9x0vu_9scheduler8executorNtBM_13LocalExecutor8schedule0NtBO_12RunnableMetaECs8hsSsqM5tuH_9delta_app(a0,0);
  v8 = __RINvNtCsjoeLmEi3xZd_10async_task4task12set_detachedzECs8hsSsqM5tuH_9delta_app(a0);
  v4 = SUB168(v8,8);
  if (!SUB168(v8,0))
    return;
  if ((void *)*v4)
    (*(void *)*v4)();
  if (!v4[1])
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v8,0),v4[1],v4[2]);
  return;
}
