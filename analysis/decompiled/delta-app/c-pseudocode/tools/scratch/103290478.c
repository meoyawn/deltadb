// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::scratch::ScratchDirectory>::read_bytes
// Address: 0x103290478; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCsjRfj4QlNGuc_5tools7scratchNtB5_16ScratchDirectory10read_bytes(void *a0)
{
  if (*(int *)((long)a0 + 0x70) != -1) {
    __RNvMNtNtCsjRfj4QlNGuc_5tools7scratch4unixNtB2_12AnchoredRoot10read_bytes((int *)((long)a0 + 0x70)); // tail-call
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("scratch anchor is present until cleanupscratch anchor is present until dropassertion failed: max_batch_bytes > 0internal nodes are nonemptynon-root leaves are nonempty",0x27,0x1096938b0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
