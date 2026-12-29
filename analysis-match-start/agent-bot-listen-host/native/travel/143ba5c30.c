// Entry: 143ba5c30
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143ba5c30(longlong *param_1,longlong *param_2,undefined1 param_3,undefined1 param_4,
                  undefined8 *param_5)

{
  uint uVar1;
  longlong lVar2;
  undefined8 uVar3;
  longlong lStack_38;
  ulonglong uStack_30;
  undefined1 uStack_28;
  undefined1 uStack_27;
  undefined8 uStack_24;
  undefined8 uStack_1c;
  
  lStack_38 = 0;
  uStack_30 = 0;
  uStack_24 = 0;
  uStack_1c = 0;
  if (&lStack_38 != param_2) {
    uVar1 = *(uint *)(param_2 + 1);
    lVar2 = *param_2;
    uStack_30 = (ulonglong)uVar1;
    if (uVar1 != 0) {
      FUN_1408132f0(&lStack_38,uVar1,0);
      func_0x0001443f7454(lStack_38,lVar2,(longlong)(int)uVar1 * 2);
    }
  }
  lVar2 = *param_1;
  uStack_24 = *param_5;
  uStack_1c = param_5[1];
  uStack_28 = param_3;
  uStack_27 = param_4;
  uVar3 = FUN_141f6db20(param_1,_DAT_1462dc0e0);
  (**(code **)(lVar2 + 0x220))(param_1,uVar3,&lStack_38);
  if (lStack_38 != 0) {
    FUN_141ca4720();
  }
  return;
}


