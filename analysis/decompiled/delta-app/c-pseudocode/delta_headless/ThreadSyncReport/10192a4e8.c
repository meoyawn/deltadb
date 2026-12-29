// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_headless::ThreadSyncReport>::is_success
// Address: 0x10192a4e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

bool __RNvMCsltTK35yF6pL_14delta_headlessNtB2_16ThreadSyncReport10is_success(void *a0)
{
  long v1; // x10
  long *v2; // x8
  long *v3; // x8
  long v4; // x10 | x9
  long v5; // x11
  
  v2 = ((long **)a0)[1];
  v1 = ((long *)a0)[2] * 0x38;
  do {
    v4 = v1;
    if (!v4) break;
    v3 = &v2[7];
    v5 = *v2;
    v2 = v3;
    v1 = v4 + -0x38;
  } while (v5 != -1);
  return v4 == 0;
}
