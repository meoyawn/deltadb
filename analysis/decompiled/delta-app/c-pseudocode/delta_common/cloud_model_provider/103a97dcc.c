// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::cloud_model_provider::CloudModelProvider>::invalidate_catalog_scope
// Address: 0x103a97dcc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs5yj3heXl1W2_12delta_common20cloud_model_providerNtB4_18CloudModelProvider24invalidate_catalog_scope(void *a0,struct_20 *a1)
{
  ((long *)a0)[9] = ((long *)a0)[9] + 1;
  *(unsigned short *)((long)a0 + 0x51) = 0x201;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(a1->field_0x0,a1->field_0x8,a1->field_0xc); // tail-call
  return;
}
