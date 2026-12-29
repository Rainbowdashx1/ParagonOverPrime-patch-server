// Requested: 141618250
// Entry: 141618250
// End: 141618379
// Status: ok

longlong *
FUN_141618250(longlong *param_1,undefined1 *param_2,longlong param_3,undefined8 param_4,
             longlong param_5,undefined4 *param_6,undefined8 param_7)

{
  longlong lVar1;
  longlong lVar2;
  longlong *plVar3;
  undefined4 uStack_58;
  undefined4 uStack_54;
  undefined4 uStack_50;
  undefined4 uStack_4c;
  undefined4 uStack_48;
  undefined4 uStack_44;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  undefined1 auStack_38 [16];
  longlong lStack_28;
  undefined1 uStack_10;
  
  if ((param_1 == (longlong *)0x0) || (lVar1 = (**(code **)(*param_1 + 0x160))(), lVar1 == 0))
  goto LAB_141618356;
  func_0x000143a54c00(auStack_38);
  lStack_28 = param_5;
  uStack_10 = 1;
  if ((param_3 == 0) || (lVar2 = FUN_141c246d0(), lVar2 == 0)) {
LAB_1416182d9:
    param_3 = 0;
  }
  else if ((*(int *)(param_3 + 0x38) < *(int *)(lVar2 + 0x38)) ||
          (*(longlong *)(*(longlong *)(param_3 + 0x30) + (longlong)*(int *)(lVar2 + 0x38) * 8) !=
           lVar2 + 0x30)) goto LAB_1416182d9;
  plVar3 = (longlong *)FUN_1436ebcb0(lVar1,param_3,0,0,auStack_38);
  if (plVar3 != (longlong *)0x0) {
    func_0x00014338be00(plVar3,*(undefined8 *)(param_5 + 0x280),0x145e417dc,param_7);
    uStack_58 = *param_6;
    uStack_54 = param_6[1];
    uStack_50 = param_6[2];
    uStack_4c = param_6[3];
    uStack_48 = param_6[4];
    uStack_44 = param_6[5];
    uStack_40 = param_6[6];
    uStack_3c = param_6[7];
    (**(code **)(*plVar3 + 0x668))(plVar3,param_5,param_4,&uStack_58);
    *param_2 = 0;
    return plVar3;
  }
LAB_141618356:
  *param_2 = 1;
  return (longlong *)0x0;
}

