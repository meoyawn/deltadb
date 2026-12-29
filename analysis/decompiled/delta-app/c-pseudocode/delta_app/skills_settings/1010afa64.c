// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::skills_settings::SkillsSettingsPage>::open_path_in_zed
// Address: 0x1010afa64; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app15skills_settingsNtB2_18SkillsSettingsPage16open_path_in_zed(char (*a0)[16],unsigned long a1,unsigned long *a2,unsigned long *a3)
{
  char v1 [16]; // q0 | stack - 0x77 | stack - 0x78
  char v2 [16]; // q1 | stack - 0xe0
  char v3; // stack - 0x78
  long v4; // tmp_ldxn | x8
  char (*v5)[16]; // x0 | x21
  struct_157 *v6; // x0 | x24
  struct_156 *v7; // x0 | x25
  unsigned long *v8; // x0 | x20
  unsigned long *v9; // x0
  unsigned long *v10; // stack - 0x70 | x0 | x19
  char *v11; // x21
  long *v12; // x24
  long v13; // tmp_ldxn | x26 | x8
  unsigned long v14; // d8 | x25
  char v15 [12]; // w1:x0
  char v16 [16]; // q2 | stack - 0xd0
  char v17 [16]; // q4 | stack - 0xc0
  char v18 [16]; // q3 | stack - 0xb0
  unsigned long v19; // d1 | stack - 0xa0
  unsigned long v20; // q1 | stack - 0x98
  unsigned long v21; // d2 | stack - 0x90
  unsigned long v22; // q2 | stack - 0x88
  unsigned long v23; // stack - 0x80 | x8
  undefined7 v24; // stack - 0x77
  unsigned long *v25; // stack - 0x70 | x0 | x19
  unsigned long v26; // stack - 0x68 | x8
  
  v10 = (unsigned long *)*a3;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8);
  if (v5) { // branch-flip
    *v5 = *a0;
    *(unsigned long *)v5[1] = *(unsigned long *)a0[1];
    v5[1][8] = 0;
    __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(&v3,&v10[0x4f],2);
    v15 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = (struct_157 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
    if (!v6) {
label_1010afcf0:
      __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort();
      (*(void *)SoftwareBreakpoint(1,0x1010afcf8))(); // jump-as-call, return-dupe
      return;
    }
    v6->field_0x0 = 0x109525948;
    v6->field_0x8 = 0x111;
    v6->field_0x10 = 0;
    v6->field_0x20 = 0;
    v6->field_0x28 = 0x10957c320;
    v6->field_0x30 = SUB128(v15,0);
    v6->field_0x38 = SUB124(v15,8);
    memcpy(&v1[1],&v24,7);
    v1[0] = v3;
    *(unsigned long *)&v1[8] = (unsigned long)v25;
    *(char (*)[16])&v6->field_0x3c[4] = *(unsigned __int128 *)v1;
    v6->field_0x50 = v26;
    v6->field_0x58 = v5;
    v6->field_0x60 = 0x10957c300;
    __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECs8hsSsqM5tuH_9delta_app(v6,0);
    v14 = a3[1];
    v13 = a3[2];
    if ((v13 != -1) && (v4 = *(long *)(v13 + 8), *(long *)(v13 + 8) = v4 + 1, v4 < 0)) {
      (*(void *)SoftwareBreakpoint(1,0x1010afcf8))();
      return;
    }
    v11 = s_10957c338;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v2,v10,s_10957c338);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = (struct_156 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x188,8);
    if (!v7) goto label_1010afccc;
    v7->field_0x20 = v14;
    *(unsigned __int128 *)v1 = *(char (*)[16])&a3[3];
    *(char (*)[16])&v7->field_0x30[0x40] = *(unsigned __int128 *)v18;
    v7->field_0x80 = v19;
    v7->field_0x88 = v20;
    v7->field_0x90 = v21;
    v7->field_0x98 = v22;
    *(char (*)[16])v7->field_0x30 = *(unsigned __int128 *)v1;
    *(char (*)[16])&v7->field_0x30[0x10] = *(unsigned __int128 *)v2;
    v7->field_0x0 = 3;
    v7->field_0x8 = (unsigned long *)v6;
    v7->field_0x10 = a1;
    v7->field_0x18 = a2;
    v7->field_0x28 = v13;
    v7->field_0xa0 = v23;
    *(char (*)[16])&v7->field_0x30[0x20] = *(unsigned __int128 *)v16;
    *(char (*)[16])&v7->field_0x30[0x30] = *(unsigned __int128 *)v17;
    v7->field_0x180 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (!v8) goto label_1010afcd8;
    *v8 = (unsigned long)v7;
    v8[1] = 0x10956ff20;
    v12 = (long *)v10[0x55];
    v13 = *v12;
    *v12 = v13 + 1;
    if (v13 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x1010afcf8))();
      return;
    }
    v14 = v10[0x56];
    v15 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
    if (!v10) goto label_1010afcf0;
    *v10 = (unsigned long)s_109525358;
    v10[1] = 0x111;
    v10[2] = 0;
    *(char *)&v10[4] = 0;
    v10[5] = (unsigned long)s_10957c338;
    v10[6] = SUB128(v15,0);
    *(int *)&v10[7] = SUB124(v15,8);
    v10[8] = (unsigned long)v12;
    v10[9] = v14;
    v9 = (unsigned long *)(*dat_1099fced8)();
    a2 = v8;
    if (*(unsigned char *)&v9[1] & 1) goto label_1010afc6c;
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
label_1010afccc:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x188);
label_1010afcd8:
    v9 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  v9 = (unsigned long *)__RINvMs0_NtNtNtNtCs82bWklYMk3w_3std3sys12thread_local6native4lazyINtB6_7StorageNtNtNtBe_6thread2id8ThreadIdzE16get_or_init_slowNvNvNvNvNtCshe69um9x0vu_9scheduler8executor32spawn_local_with_source_location9thread_id2ID27___rust_std_internal_init_fnECs8hsSsqM5tuH_9delta_app(v9,0);
label_1010afc6c:
  v10[10] = *v9;
  v10[0xb] = (unsigned long)a2;
  v10[0xc] = 0x10956fb98;
  v10[0xd] = (unsigned long)v11;
  __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMNtCshe69um9x0vu_9scheduler8executorNtBM_13LocalExecutor8schedule0NtBO_12RunnableMetaECs8hsSsqM5tuH_9delta_app(v10,0);
  v3 = 1;
  v25 = v10;
  __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8hsSsqM5tuH_9delta_app(&v3);
  return;
}
