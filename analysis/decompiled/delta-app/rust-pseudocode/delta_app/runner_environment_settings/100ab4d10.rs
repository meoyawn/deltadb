// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::runner_environment_settings::RunnerEnvironmentSettingsPage>::begin_mutation
// Address: 0x100ab4d10; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app27runner_environment_settingsNtB2_29RunnerEnvironmentSettingsPage14begin_mutation(mut a0: *mut (), mut a1: *mut struct_20)
{
  let mut v1: i64; // tmp_ldxn | x8
  let mut v2: i64; // tmp_ldxn | x0 | x8
  let mut v3: *mut i64; // x8
  
  *((a0 as i64 + 0xb0) as *mut u8) = 1;
  if *((a0 as i64 + 0x10) as *mut u8) != 0xff && 0x18 < *((a0 as i64 + 0x10) as *mut u8) {
    v3 = *(((a0 as i64 + 0x18) as *mut u64) as *mut *mut i64);
    v2 = *v3;
    *v3 = v2 + -1;
    LORelease();
    if v2 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch((a0 as i64 + 0x18) as *mut u64);
    }
  }
  *((a0 as i64 + 0x10) as *mut u8) = 0xff;
  if *((a0 as i64 + 0x90) as *mut i32) != 0 {
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop((a0 as i64 + 0x90) as *mut i32);
    v2 = *((a0 as i64 + 0x98) as *mut i64);
    if v2 != -1 {
      v1 = *((v2 + 8) as *mut i64);
      *((v2 + 8) as *mut i64) = v1 + -1;
      LORelease();
      if v1 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,0x50,8);
      }
    }
  }
  *((a0 as i64 + 0x90) as *mut u32) = 0;
  if *((a0 as i64 + 0x28) as *mut u8) != 0xff && 0x18 < *((a0 as i64 + 0x28) as *mut u8) {
    v3 = *(((a0 as i64 + 0x30) as *mut u64) as *mut *mut i64);
    v2 = *v3;
    *v3 = v2 + -1;
    LORelease();
    if v2 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch((a0 as i64 + 0x30) as *mut u64);
    }
  }
  *((a0 as i64 + 0x28) as *mut u8) = 0xff;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify((*a1).field_0x0,(*a1).field_0x8,(*a1).field_0xc); // tail-call
  return;
}
