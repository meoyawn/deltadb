// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::production_database_settings::ProductionDatabaseSettingsView>::show_switch_error
// Address: 0x100ad7924; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs8hsSsqM5tuH_9delta_app28production_database_settingsNtB4_30ProductionDatabaseSettingsView17show_switch_error(char (*a0)[16],void *a1,struct_155 *a2)
{
  char v1 [16]; // q0 | stack - 0x168 | stack - 0x16c | stack - 0x170
  char v2 [16]; // q1 | stack - 0x158 | stack - 0x160
  char v3 [32]; // stack - 0x320
  unsigned long v4; // d1 | stack - 0x190
  char v5 [8]; // stack - 0x1b0
  unsigned int v6; // stack - 0x170
  char v7 [328]; // stack - 0x300
  long v8; // stack - 0x1b8 | x20
  long v9; // tmp_ldxn | x0 | x8
  long v10; // tmp_ldxn | x8
  long v11; // stack - 0x1b8 | x20
  long v12; // stack - 0x1a8 | x0
  unsigned long v13; // q1 | stack - 0x188
  char v14 [16]; // q2 | stack - 0x180
  unsigned int v15; // stack - 0x16c
  unsigned long v16; // stack - 0x168
  unsigned long v17; // stack - 0x160
  unsigned long v18; // d0 | stack - 0x158
  unsigned long v19; // d1 | stack - 0x150 | stack - 0x190
  unsigned long v20; // q1 | stack - 0x148 | stack - 0x188
  char v21 [16]; // q2 | stack - 0x140 | stack - 0x180
  
  a0[2][1] = 0;
  v11 = a2->field_0x0;
  *(long *)(v11 + 0x568) = *(long *)(v11 + 0x568) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs5yj3heXl1W2_12delta_common12error_banner11InlineErrorECs8hsSsqM5tuH_9delta_app(v3,v11 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v4,v3);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v5,v3);
  v8 = v11;
  memcpy(&v6,a1,0x130);
  __RNvMs3_NtCs5yj3heXl1W2_12delta_common12error_bannerNtB5_11InlineError3new(v7,&v6,&v8);
  if (v12 != -1) {
    v9 = *(long *)(v12 + 8);
    *(long *)(v12 + 8) = v9 + -1;
    LORelease();
    if (v9 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x50,8);
    }
  }
  if (*(long *)(v11 + 0x148)) // branch-flip
    v18 = *(unsigned long *)(*(long *)(v11 + 0x140) + *(long *)(v11 + 0x148) * 8 + -8);
  else {
    v18 = 0;
  }
  v19 = v4;
  v20 = v13;
  memcpy(&v21,&v14,0x10);
  v17 = SUB168(dat_1078033f0,8);
  v16 = SUB168(dat_1078033f0,0);
  v6 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v11,&v6);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs5yj3heXl1W2_12delta_common12error_banner11InlineErrorECs8hsSsqM5tuH_9delta_app(&v6,v11 + 0x28,v3,v7);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v11);
  if (*(int *)*a0) {
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a0);
    v9 = *(long *)&(*a0)[8];
    if (v9 != -1) {
      v10 = *(long *)(v9 + 8);
      *(long *)(v9 + 8) = v10 + -1;
      LORelease();
      if (v10 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,0x50,8);
      }
    }
  }
  *(unsigned int *)&v1[4] = v15;
  *(unsigned int *)v1 = v6;
  *(unsigned long *)&v1[8] = v16;
  *(unsigned long *)&v2[8] = v18;
  *(unsigned long *)v2 = v17;
  *a0 = *(unsigned __int128 *)v1;
  a0[1] = *(unsigned __int128 *)v2;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v11,a2->field_0x8,a2->field_0xc);
  return;
}
