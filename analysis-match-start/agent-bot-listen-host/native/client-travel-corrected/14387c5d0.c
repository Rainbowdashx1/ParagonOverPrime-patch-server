// Entry: 14387c5d0
// Status: ok

void FUN_14387c5d0(longlong *param_1)

{
  longlong lVar1;
  
  if ((param_1[0x54] != param_1[0x4a]) &&
     (lVar1 = (**(code **)(*param_1 + 0x160))(),
     0.5 < *(float *)(lVar1 + 0x5a0) - *(float *)(param_1 + 0xaa))) {
    FUN_143ba57c0(param_1,param_1[0x4a]);
    *(undefined4 *)(param_1 + 0xaa) = *(undefined4 *)(lVar1 + 0x5a0);
  }
  return;
}


