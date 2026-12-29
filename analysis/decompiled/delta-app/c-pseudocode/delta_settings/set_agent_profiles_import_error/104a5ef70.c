// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::set_agent_profiles_import_error
// Address: 0x104a5ef70; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings31set_agent_profiles_import_error(char (*a0)[16],unsigned long a1) // return-dupe
{
  long *v1; // x0
  void *v2; // x0
  char (*v3)[16]; // x0 | x21
  unsigned long v4; // x2
  long v5; // x1 | x21
  void *v6; // x22
  
  v1 = (long *)__RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App6globalNtCse8sEpx4w0MC_14delta_settings15SettingsRuntimeEBN_(a1,0x1098753c0);
  v5 = *(long *)*a0;
  if (*v1 != -1) { // branch-flip
    if ((v5 != -1) && (v4 = v1[2], v4 == *(unsigned long *)a0[1])) {
      v6 = ((void **)*a0)[1];
      v2 = (void *)v1[1];
      if (!memcmp(v2,v6,v4)) {
        if (v5) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5,1); // tail-call
          return;
        }
        return;
      }
    }
  }
  else if (v5 == -1)
    return;
  v3 = (char (*)[16])__RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10global_mutNtCse8sEpx4w0MC_14delta_settings15SettingsRuntimeEBS_(a1,0x1098753d8);
  v5 = *(long *)*v3;
  if (v5 != -1 && v5)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&(*v3)[8],v5,1);
  *v3 = *a0;
  *(unsigned long *)v3[1] = *(unsigned long *)a0[1];
  __RINvXs_CsknDSj2gI8Pz_4gpuiNtNtB5_3app3AppNtB5_16BorrowAppContext13update_globalNtCse8sEpx4w0MC_14delta_settings8SettingsuNCNvB1h_31set_agent_profiles_import_error0EB1h_(a1,0x1098753f0); // tail-call
  return;
}
