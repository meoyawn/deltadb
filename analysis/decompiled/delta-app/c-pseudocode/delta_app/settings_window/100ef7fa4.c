// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::settings_window::ConfigurationThread>::create
// Address: 0x100ef7fa4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app15settings_windowNtB2_19ConfigurationThread6create(unsigned long a0,unsigned long a1,unsigned long a2,unsigned long *a3) // return-dupe
{
  char v1 [48]; // stack - 0x78
  unsigned long v2; // stack - 0x48
  unsigned long v3; // x0
  char (*v4)[16]; // stack - 0x40 | x0
  unsigned long v5; // stack - 0x38
  
  if (a0 & 1) {
    __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window15activate_window(a2);
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow26create_global_rules_thread(v1,a1,a2,a3);
    return;
  }
  v3 = *a3;
  if (!*(char *)(__RNvCse8sEpx4w0MC_14delta_settings7current(v3) + 0x1d8))
    return;
  __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window15activate_window(a2);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4a,1);
  if (!v4)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x4a); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *(unsigned long *)v4[2] = dat_10780a8cd;
  *(unsigned long *)&v4[2][8] = dat_10780a8d5;
  *(unsigned long *)v4[3] = dat_10780a8dd;
  *(unsigned long *)&v4[3][8] = CONCAT62(dat_10780a8e7,dat_10780a8e5);
  *(unsigned long *)&v4[3][10] = CONCAT26(dat_10780a8ed,dat_10780a8e7);
  *(unsigned long *)&v4[4][2] = dat_10780a8ef;
  *v4 = dat_10780a8ad;
  v4[1] = dat_10780a8bd;
  v2 = 0x4a;
  v5 = 0x4a;
  __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow37create_projectless_thread_with_prompt(v1,a1,&v2,a2,a3);
  return;
}
