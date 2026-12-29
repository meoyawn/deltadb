// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_ipc::Acceptor>::accept
// Address: 0x101f1d06c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs8_CslVgUnQAawMN_9delta_ipcNtB5_8Acceptor6accept(struct_64 *a0)
{
  int v1; // stack - 0x98 | w8
  unsigned int v2; // stack - 0x94 | w9
  unsigned long v3; // stack - 0x90 | x8
  
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net8listenerNtB4_12UnixListener6accept(&v1);
  if (v1 == 1) {
    a0->field_0x8 = v3;
    a0->field_0x0 = 1;
    return;
  }
  a0->field_0x0 = 0;
  a0->field_0x4 = v2;
  return;
}
