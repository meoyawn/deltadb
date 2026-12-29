// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::PreparedAgentRequest>::with_thread_id
// Address: 0x103563b48; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest14with_thread_id(void *a0,void *a1,char (*a2)[16])
{
  char v1 [16]; // d0 | q0 | stack - 0x50
  long v2; // x1
  unsigned long v3; // stack - 0x40 | x8
  
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1,a2);
  v2 = *(long *)((long)a1 + 0x68);
  if (v2 != -1 && v2)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)a1)[0xe],v2,1);
  *(long *)((long)a1 + 0x68) = *(unsigned long *)v1;
  ((unsigned long *)a1)[0xe] = *(unsigned long *)&v1[8];
  ((unsigned long *)a1)[0xf] = v3;
  if (((long *)a1)[0x44] == 2) {
    memcpy(a0,a1,0x348);
    if (*(long *)*a2) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)*a2)[1],*(long *)*a2,1); // tail-call
      return;
    }
    return;
  }
  *(unsigned __int128 *)v1 = *a2;
  v3 = *(unsigned long *)a2[1];
  v2 = ((long *)a1)[0x51];
  if ((v2 != -1) && (v2))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)a1)[0x52],v2,1);
  ((unsigned long *)a1)[0x51] = *(unsigned long *)v1;
  ((unsigned long *)a1)[0x52] = *(unsigned long *)&v1[8];
  ((unsigned long *)a1)[0x53] = v3;
  memcpy(a0,a1,0x348); // tail-call
  return;
}
