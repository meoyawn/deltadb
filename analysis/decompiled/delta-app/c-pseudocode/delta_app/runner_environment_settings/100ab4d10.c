// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::runner_environment_settings::RunnerEnvironmentSettingsPage>::begin_mutation
// Address: 0x100ab4d10; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app27runner_environment_settingsNtB2_29RunnerEnvironmentSettingsPage14begin_mutation(void *a0,struct_20 *a1)
{
  long v1; // tmp_ldxn | x8
  long v2; // tmp_ldxn | x0 | x8
  long *v3; // x8
  
  ((char *)a0)[0xb0] = 1;
  if (((unsigned char *)a0)[0x10] != 0xff && 0x18 < ((unsigned char *)a0)[0x10]) {
    v3 = *(long **)(unsigned long *)((long)a0 + 0x18);
    v2 = *v3;
    *v3 = v2 + -1;
    LORelease();
    if (v2 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch((unsigned long *)((long)a0 + 0x18));
    }
  }
  ((char *)a0)[0x10] = 0xff;
  if (*(int *)((long)a0 + 0x90)) {
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop((int *)((long)a0 + 0x90));
    v2 = ((long *)a0)[0x13];
    if (v2 != -1) {
      v1 = *(long *)(v2 + 8);
      *(long *)(v2 + 8) = v1 + -1;
      LORelease();
      if (v1 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,0x50,8);
      }
    }
  }
  ((unsigned int *)a0)[0x24] = 0;
  if (((unsigned char *)a0)[0x28] != 0xff && 0x18 < ((unsigned char *)a0)[0x28]) {
    v3 = *(long **)(unsigned long *)((long)a0 + 0x30);
    v2 = *v3;
    *v3 = v2 + -1;
    LORelease();
    if (v2 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch((unsigned long *)((long)a0 + 0x30));
    }
  }
  ((char *)a0)[0x28] = 0xff;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(a1->field_0x0,a1->field_0x8,a1->field_0xc); // tail-call
  return;
}
