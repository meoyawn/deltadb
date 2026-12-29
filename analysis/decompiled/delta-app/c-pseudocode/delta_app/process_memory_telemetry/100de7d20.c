// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::process_memory_telemetry::ProcessMemoryMonitor>::sample
// Address: 0x100de7d20; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app24process_memory_telemetryNtB2_20ProcessMemoryMonitor6sample(struct_35 *a0)
{
  unsigned long v1; // d0 | q0 | stack - 0x38 | stack - 0x40 | x10 | x11 | x12 | x8 | x9
  unsigned int v2; // w0
  char v3 [64]; // stack - 0x80
  unsigned long v4; // d0 | q0 | stack - 0x40 | x9
  unsigned long v5; // d0 | q0 | stack - 0x38 | x8
  
  v2 = a0->field_0x98;
  if (proc_pid_rusage(v2,0,v3))
    return;
  if (a0->field_0x0 == 2 && !a0->field_0x8) {
    a0->field_0x0 = 1;
    a0->field_0x8 = 0;
    a0->field_0x10 = v5;
    a0->field_0x18 = 0;
    a0->field_0x20 = v5;
    a0->field_0x28 = v5;
    a0->field_0x30 = v5;
    a0->field_0x38 = v5;
    a0->field_0x40 = v4;
    a0->field_0x48 = 0;
    a0->field_0x50 = v4;
    a0->field_0x58 = v4;
    a0->field_0x60 = v4;
    a0->field_0x68 = v4;
    a0->field_0x70 = 1;
    return;
  }
  v1 = v4;
  if (a0->field_0x60 <= v4)
    v1 = a0->field_0x60;
  a0->field_0x58 = v4;
  a0->field_0x60 = v1;
  v1 = v4;
  if (v4 <= a0->field_0x68)
    v1 = a0->field_0x68;
  a0->field_0x68 = v1;
  v1 = a0->field_0x48;
  if (CARRY8(a0->field_0x40,v4))
    v1 += 1;
  a0->field_0x40 = a0->field_0x40 + v4;
  a0->field_0x48 = v1;
  if (a0->field_0x0 & 1) {
    v1 = v5;
    if (a0->field_0x30 <= v5)
      v1 = a0->field_0x30;
    a0->field_0x28 = v5;
    a0->field_0x30 = v1;
    v1 = v5;
    if (v5 <= a0->field_0x38)
      v1 = a0->field_0x38;
    a0->field_0x38 = v1;
    v1 = a0->field_0x18;
    if (CARRY8(a0->field_0x10,v5))
      v1 += 1;
    a0->field_0x10 = a0->field_0x10 + v5;
    a0->field_0x18 = v1;
  }
  a0->field_0x70 = a0->field_0x70 + 1;
  return;
}
