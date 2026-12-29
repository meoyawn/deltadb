// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::connection::Connection<acp_client::agent_connections::ForegroundWork>>::enqueue
// Address: 0x102098e34; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCslNuI3ivjBNK_10acp_client10connectionINtB2_10ConnectionNtNtB4_17agent_connections14ForegroundWorkE7enqueueCskBvt0J3yUNa_11acp_harness(unsigned long *a0,void *a1,unsigned long a2,unsigned long *a3)
{
  unsigned long v1; // x10
  unsigned long v2; // x12 | x9
  bool v3; // tmp
  long v4; // tmp_ldxn | x8
  unsigned long *v5; // tmp_stxn | x0
  long v6; // x12 | x9
  long v7; // x22
  
  v7 = ((long *)a1)[2];
  if (v7) {
    v6 = *(unsigned long *)(v7 + 0x20);
    while (v6 <= -1) {
      if (!((v6 ^ 0xffffffffffffffff) & 0x7fffffffffffffff)) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("buffer space exhausted; sending this messages would overflow the stateCLAUDE.mdCLAUDE.local.mdAGENTS.md.claude/CLAUDE.mdsessionUpdateadditional directoriesMCP transport",0x46,0x10960b170);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
      v1 = v6 + 1;
      v2 = *(unsigned long *)(v7 + 0x20);
      v3 = v2 == v6;
      v6 = v2;
      if (v3) {
        *(unsigned long *)(v7 + 0x20) = v1 | 0x8000000000000000;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v5 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
        if (v5) {
          *v5 = a2;
          v5[1] = (unsigned long)a3;
          v5[2] = 0;
          LOAcquire();
          v4 = *(long *)(v7 + 0x10);
          *(long *)(v7 + 0x10) = (long)v5;
          LORelease();
          *(unsigned long **)(v4 + 0x10) = v5;
          __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v7 + 0x30);
          *a0 = 0xffffffffffffffff;
          return;
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
      }
    }
  }
  if ((void *)*a3)
    (*(void *)*a3)(a2);
  if (a3[1])
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2,a3[1],a3[2]);
  *a0 = 0x800000000000000a;
  return;
}
