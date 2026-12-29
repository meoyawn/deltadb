// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::agent_messages::record_subthread_report
// Address: 0x102442f7c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs9gzNNEMJy83_12delta_runner14agent_messages23record_subthread_report(unsigned long a0,unsigned long a1,char a2,char a3) // return-dupe x2
{
  char v1; // stack - 0x4a | w2
  char v2; // stack - 0x49 | w3
  long *v3; // stack - 0x28 | x0 | x19
  unsigned long v4; // stack - 0x48 | x0
  long v5; // tmp_ldxn | x8
  long *v6; // x0 | x19
  unsigned long v7; // stack - 0x40 | x1
  char *v8; // stack - 0x38 | x8
  char *v9; // stack - 0x30 | x9
  
  v8 = &v1;
  v9 = &v2;
  v1 = a2;
  v2 = a3;
  v4 = a0;
  v7 = a1;
  v6 = (long *)__RNvCscGBhQFTJiu4_15delta_telemetry17installed_ingress();
  if (!v6)
    return;
  v3 = v6;
  __RINvMNtCscGBhQFTJiu4_15delta_telemetry8pipelineNtB3_16TelemetryIngress13enqueue_eventNtB3_13OutgoingEventNCINvB5_10emit_eventNtNtNtB5_6events15agent_messaging21AgentMessageSentEventNCNvNtCs9gzNNEMJy83_12delta_runner14agent_messages23record_subthread_report0E0EB2Z_(&v3,&v4);
  v5 = *v6;
  *v6 = v5 + -1;
  LORelease();
  if (v5 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCscGBhQFTJiu4_15delta_telemetry8pipeline9TelemetryE9drop_slowBK_(&v3);
  return;
}
