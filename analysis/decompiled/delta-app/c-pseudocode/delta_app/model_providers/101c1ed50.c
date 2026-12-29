// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::model_providers::open_ai_subscribed::OpenAiSubscribedModelProvider>::sign_in
// Address: 0x101c1ed50; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtNtCsf6Ugp14WWaS_9delta_app15model_providers18open_ai_subscribedNtB4_29OpenAiSubscribedModelProvider7sign_in(void *a0,struct_152 *a1) // return-dupe x2
{
  unsigned int v1; // w21
  unsigned int v2; // w22
  unsigned int v3; // tmp
  unsigned int v4; // tmp
  long v5; // stack - 0xc0 | x8
  unsigned long v6; // d0 | stack - 0xe0
  char v7 [16]; // q1 | stack - 0xa8
  long v8; // tmp_ldxn | x24 | x8
  long v9; // tmp_ldxn | x8
  struct_151 *v10; // x0 | x23
  struct_34 *v11; // x0
  long v12; // x19
  char v13 [16]; // q0 | stack - 0xf0 | x1:x0
  unsigned long v14; // d2 | stack - 0xf0
  unsigned long v15; // q2 | stack - 0xe8
  unsigned long v16; // q0 | stack - 0xd8
  unsigned long v17; // d1 | stack - 0xd0
  unsigned long v18; // q1 | stack - 0xc8
  long v19; // stack - 0xb8 | x9
  char v20 [16]; // q2 | stack - 0x98
  char v21 [16]; // q4 | stack - 0x88
  char v22 [16]; // q3 | stack - 0x78
  unsigned long v23; // d1 | stack - 0x68
  unsigned long v24; // q1 | stack - 0x60
  unsigned long v25; // d2 | stack - 0x58
  unsigned long v26; // q2 | stack - 0x50
  unsigned long v27; // stack - 0x48 | x8
  
  if (((unsigned char *)a0)[0x260] & 1)
    return;
  v12 = a1->field_0x0;
  v13 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v12 + 0x28,((unsigned int *)a0)[0x54],((unsigned int *)a0)[0x55]);
  if ((SUB168(v13,0)) && ((**(void **)(SUB168(v13,8) + 0x18))(&v5), v19 == 0x22a9e62a4aef519b && v5 == 0x24dcddb6fbfbadb6)) {
    if (*(unsigned char *)(SUB168(v13,0) + 0x491) & 1)
      return;
    ((char *)a0)[0x260] = 1;
    if ((((unsigned char *)a0)[0x1d0] != 0xff) && (0x19 <= ((unsigned char *)a0)[0x1d0])) {
      v8 = *((long **)a0)[0x3b];
      *((long **)a0)[0x3b] = v8 + -1;
      LORelease();
      if (v8 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch((long)a0 + 0x1d8);
      }
    }
    ((char *)a0)[0x1d0] = 0xff;
    v1 = a1->field_0x8;
    v2 = a1->field_0xc;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v12,v1,v2);
    v8 = *((long **)a0)[0x2e];
    *((long **)a0)[0x2e] = v8 + 1;
    if (v8 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x101c1ef8c))(); // jump-as-call, return-dupe
      return;
    }
    v13 = *(char (*)[16])((long)a0 + 0x170);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v6,(long)a0 + 0x150);
    v8 = a1->field_0x10;
    if ((v8 != -1) && (v9 = *(long *)(v8 + 8), *(long *)(v8 + 8) = v9 + 1, v9 < 0)) {
      (*(void *)SoftwareBreakpoint(1,0x101c1ef8c))();
      return;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v7,v12,0x1095e6f70);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = (struct_151 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4f8,8);
    if (v10) { // branch-flip
      v14 = SUB168(v13,0);
      v15 = SUB168(v13,8);
      v10->field_0x0 = v14;
      v10->field_0x8 = v15;
      v10->field_0x10 = v6;
      v10->field_0x18 = v16;
      v10->field_0x20 = v17;
      v10->field_0x28 = v18;
      v9 = a1[1].field_0x0;
      v3 = a1[1].field_0x8;
      v4 = a1[1].field_0xc;
      *(char (*)[16])&v10->field_0x40[0x40] = *(unsigned __int128 *)v22;
      v10->field_0x90 = v23;
      v10->field_0x98 = v24;
      v10->field_0xa0 = v25;
      v10->field_0xa8 = v26;
      *(long *)&v10->field_0x40[0] = v9;
      *(unsigned int *)&v10->field_0x40[8] = v3;
      *(unsigned int *)&v10->field_0x40[0xc] = v4;
      *(char (*)[16])&v10->field_0x40[0x10] = *(unsigned __int128 *)v7;
      v10->field_0x30 = v1;
      v10->field_0x34 = v2;
      v10->field_0x38 = v8;
      v10->field_0xb0 = v27;
      *(char (*)[16])&v10->field_0x40[0x20] = *(unsigned __int128 *)v20;
      *(char (*)[16])&v10->field_0x40[0x30] = *(unsigned __int128 *)v21;
      v10->field_0x4f0 = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = (struct_34 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
      if (v11) {
        v11->field_0x0 = (unsigned long *)v10;
        v11->field_0x8 = 0x1095e0b00;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsf6Ugp14WWaS_9delta_app(&v5,v12 + 0x298,v11,0x1095e0900,0x1095e6f70);
        __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCsf6Ugp14WWaS_9delta_app(&v5);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x4f8);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::model_providers::grok::auth::Stateentity released",4,"delta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::model_providers::grok::auth::Stateentity released",0x26,0x1095e0888);
  (*(void *)SoftwareBreakpoint(1,0x101c1ef8c))();
  return;
}
