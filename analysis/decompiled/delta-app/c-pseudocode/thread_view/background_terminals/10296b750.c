// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::background_terminals::BackgroundTerminals>::output_store
// Address: 0x10296b750; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs8IpwkmZUuEM_11thread_view20background_terminalsNtB4_19BackgroundTerminals12output_store(struct_107 *a0)
{
  long v1; // tmp_ldxn | x8
  long *v2; // x1
  
  v2 = a0->field_0x8;
  v1 = *a0->field_0x0;
  *a0->field_0x0 = v1 + 1;
  if (0 <= v1) {
    v1 = *v2;
    *v2 = v1 + 1;
    if (0 <= v1)
      return;
  }
  (*(void *)SoftwareBreakpoint(1,0x10296b77c))(); // jump-as-call
  return;
}
