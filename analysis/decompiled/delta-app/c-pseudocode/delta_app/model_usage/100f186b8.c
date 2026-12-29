// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::model_usage::initialize_usage_schema
// Address: 0x100f186b8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvNtCs8hsSsqM5tuH_9delta_app11model_usage23initialize_usage_schema(void)
{
  long v1; // x20
  long v2; // stack - 0x38 | x19
  int v3; // stack - 0x40 | w8
  long v4; // x0 | x1
  void *v5; // pc | x21
  unsigned __int128 v6; // x1:x0
  int v7; // stack - 0x3c | w8
  long v8; // stack - 0x38 | x19
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&v3);
  v2 = v8;
  v1 = CONCAT44(v7,v3);
  if (!v1)
    return v8;
  v4 = __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12ensure_table(v1,v8);
  if (!v4) {
    __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&v3,v1,*(unsigned long *)(v2 + 0x38),(char *)0x107bb7e75,0x1a);
    if (v3 == 1)
      return v8;
    if (v7)
      return 0;
    v5 = *(void **)(v2 + 0x40);
    v6 = (*v5)(v1,(char *)0x107bb759d,0x35e,8,0);
    v4 = SUB168(v6,8);
    if (((!(SUB168(v6,0) & 1)) && (v6 = (*v5)(v1,(char *)0x107bb78fb,0xe8,8,0), v4 = SUB168(v6,8), SUB168(v6,0) != 1)) || (!v4))
      return __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta13write_version(v1,v2,(char *)0x107bb7e75,0x1a,1); // tail-call
  }
  return v4;
}
