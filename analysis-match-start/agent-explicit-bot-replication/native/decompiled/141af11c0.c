
void FUN_141af11c0(longlong *param_1,longlong *param_2)

{
  uint uVar1;
  longlong lVar2;
  undefined8 uVar3;
  longlong lStack_18;
  ulonglong uStack_10;
  
  lStack_18 = 0;
  uStack_10 = 0;
  if (&lStack_18 != param_2) {
    uVar1 = *(uint *)(param_2 + 1);
    lVar2 = *param_2;
    uStack_10 = (ulonglong)uVar1;
    if (uVar1 == 0) {
      uStack_10 = 0;
    }
    else {
      FUN_1408132f0(&lStack_18,uVar1,0);
      func_0x0001443f7454(lStack_18,lVar2,(longlong)(int)uVar1 * 2);
    }
  }
  lVar2 = *param_1;
  uVar3 = FUN_141f6db20(param_1,uRam00000001460ac658);
  (**(code **)(lVar2 + 0x220))(param_1,uVar3,&lStack_18);
  if (lStack_18 != 0) {
    FUN_141ca4720();
  }
  return;
}

