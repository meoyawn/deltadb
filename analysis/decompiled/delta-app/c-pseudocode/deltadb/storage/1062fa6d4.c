// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::storage::sqlite_connection::Row>::into_values
// Address: 0x1062fa6d4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_3Row11into_values(char (*a0)[16],char (*a1)[16])
{
  long v1; // x9
  long *v2; // x8
  
  *a0 = *a1;
  *(unsigned long *)a0[1] = *(unsigned long *)a1[1];
  v2 = *(long **)&a1[1][8];
  v1 = *v2 + -1;
  *v2 = v1;
  if (v1)
    return;
  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&a1[1][8]); // tail-call
  return;
}
