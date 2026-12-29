// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::repository_store::RepositoryStore>::newest
// Address: 0x1060fe9e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs4_NtCs3D23YHuNlAj_7deltadb16repository_storeNtB5_15RepositoryStore6newest(char *a0,void *a1,unsigned long a2)
{
  char *v1; // x0
  char v2; // w9
  long v3; // x9
  long v4; // x19
  char v5; // wzr
  
  v4 = ((long *)a1)[0x10];
  if (*(char *)(v4 + 0x10)) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v4 + 0x10,a2,0xffffffff);
    v3 = *(long *)(v4 + 0x28);
    if (!v3) {
      v2 = 0;
      goto label_1060fea2c;
    }
  }
  else {
    *(char *)(v4 + 0x10) = '\x01';
    v3 = *(long *)(v4 + 0x28);
    v2 = 0;
    if (!v3) goto label_1060fea2c;
  }
  *(char (*)[16])&a0[1] = *(char (*)[16])(*(long *)(v4 + 0x20) + v3 * 0xb0 + -0x20);
  v2 = 1;
label_1060fea2c:
  *a0 = v2;
  v1 = (char *)(v4 + 0x10);
  if (*v1 != '\x01') {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0); // tail-call
    return;
  }
  *v1 = v5;
  return;
}
