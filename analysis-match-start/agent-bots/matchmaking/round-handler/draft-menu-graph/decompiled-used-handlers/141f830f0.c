// Entry: 141f830f0
// Requested addresses: 141f830f0
// Status: ok

void FUN_141f830f0(undefined8 param_1,longlong param_2)

{
  byte bVar1;
  int aiStackX_10 [6];
  
  aiStackX_10[0] = 0;
  bVar1 = **(byte **)(param_2 + 0x20);
  *(byte **)(param_2 + 0x20) = *(byte **)(param_2 + 0x20) + 1;
  (**(code **)((ulonglong)bVar1 * 8 + 0x146194490))
            (*(undefined8 *)(param_2 + 0x18),param_2,aiStackX_10);
  *(longlong *)(param_2 + 0x20) =
       (longlong)aiStackX_10[0] + *(longlong *)(*(longlong *)(param_2 + 0x10) + 0x60);
  return;
}


