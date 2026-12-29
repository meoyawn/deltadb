// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::subscription::EditSubscription>::consume
// Address: 0x1060583e0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs3D23YHuNlAj_7deltadb12subscriptionNtB4_16EditSubscription7consume(unsigned long *a0,long *a1)
{
  long v1; // x9
  unsigned long v2; // q0
  
  v1 = *a1;
  if (!*(long *)(v1 + 0x10)) {
    v2 = *(unsigned long *)(v1 + 0x20);
    *a0 = *(unsigned long *)(v1 + 0x18);
    a0[1] = v2;
    a0[2] = *(unsigned long *)(v1 + 0x28);
    *(unsigned long *)(v1 + 0x18) = 0;
    *(unsigned long *)(v1 + 0x20) = 8;
    *(unsigned long *)(v1 + 0x28) = 0;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1099426d8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
