// Entry: 143827f80
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143827f80(longlong *param_1)

{
  undefined4 *puVar1;
  undefined1 auVar2 [16];
  int iVar3;
  longlong lVar4;
  undefined8 *puVar5;
  undefined8 uVar6;
  longlong lVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  undefined8 uStack_78;
  undefined4 uStack_70;
  undefined8 uStack_6c;
  undefined4 uStack_64;
  undefined8 uStack_60;
  undefined4 uStack_58;
  undefined1 auStack_54 [12];
  float fStack_48;
  float fStack_44;
  float fStack_40;
  float fStack_3c;
  undefined1 auStack_38 [24];
  undefined8 uStack_20;
  undefined8 uStack_18;
  undefined1 uStack_10;
  uint uStack_c;
  
  if (param_1[0x4b] != 0) {
    return;
  }
  iVar3 = FUN_14339d740();
  if (iVar3 == 3) {
    return;
  }
  if (param_1[0x47] == 0) {
    return;
  }
  lVar4 = FUN_143ac8490();
  if (lVar4 == 0) {
    return;
  }
  lVar7 = param_1[0x47];
  if (*(int *)(lVar7 + 0x38) < *(int *)(lVar4 + 0x38)) {
    return;
  }
  if (*(longlong *)(*(longlong *)(lVar7 + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) !=
      lVar4 + 0x30) {
    return;
  }
  if (lVar7 == 0) {
    return;
  }
  func_0x000143a54c00(auStack_38);
  uStack_20 = func_0x00014126d210(param_1);
  uStack_10 = 1;
  uStack_18 = FUN_143398d10(param_1);
  lVar4 = param_1[0x26];
  uStack_c = uStack_c | 0x40;
  if (lVar4 == 0) {
    uVar8 = (undefined4)_DAT_146106d00;
    uVar9 = (undefined4)((ulonglong)_DAT_146106d00 >> 0x20);
    uStack_64 = _DAT_146106d08;
  }
  else {
    fStack_48 = *(float *)(lVar4 + 0x1c0);
    fStack_44 = *(float *)(lVar4 + 0x1c4);
    fStack_40 = *(float *)(lVar4 + 0x1c8);
    fStack_3c = *(float *)(lVar4 + 0x1cc);
    auVar2._4_4_ = -(uint)(fStack_44 != *(float *)(lVar4 + 0x184));
    auVar2._0_4_ = -(uint)(fStack_48 != *(float *)(lVar4 + 0x180));
    auVar2._8_4_ = -(uint)(fStack_40 != *(float *)(lVar4 + 0x188));
    auVar2._12_4_ = -(uint)(fStack_3c != *(float *)(lVar4 + 0x18c));
    iVar3 = movmskps((int)uStack_18,auVar2);
    lVar7 = lVar4;
    if (iVar3 != 0) {
      *(float *)(lVar4 + 0x180) = fStack_48;
      *(float *)(lVar4 + 0x184) = fStack_44;
      *(float *)(lVar4 + 0x188) = fStack_40;
      *(float *)(lVar4 + 0x18c) = fStack_3c;
      puVar5 = (undefined8 *)FUN_141d09d00(&fStack_48,auStack_54);
      *(undefined8 *)(lVar4 + 400) = *puVar5;
      *(undefined4 *)(lVar4 + 0x198) = *(undefined4 *)(puVar5 + 1);
      lVar7 = param_1[0x26];
    }
    uVar8 = (undefined4)*(undefined8 *)(lVar4 + 400);
    uVar9 = (undefined4)((ulonglong)*(undefined8 *)(lVar4 + 400) >> 0x20);
    puVar1 = (undefined4 *)(lVar4 + 0x198);
    lVar4 = lVar7;
    uStack_64 = *puVar1;
  }
  uStack_6c = CONCAT44(uVar9,uVar8);
  if (lVar4 == 0) {
    uStack_78 = _DAT_146106cf0;
    uStack_70 = _DAT_146106cf8;
  }
  else {
    uStack_78 = *(undefined8 *)(lVar4 + 0x1d0);
    uStack_70 = *(undefined4 *)(lVar4 + 0x1d8);
  }
  uStack_60 = uStack_78;
  uStack_58 = uStack_70;
  if ((param_1[0x47] != 0) && (lVar4 = FUN_143ac8490(), lVar4 != 0)) {
    lVar7 = param_1[0x47];
    if ((*(int *)(lVar4 + 0x38) <= *(int *)(lVar7 + 0x38)) &&
       (*(longlong *)(*(longlong *)(lVar7 + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) ==
        lVar4 + 0x30)) goto LAB_14382813d;
  }
  lVar7 = 0;
LAB_14382813d:
  uVar6 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar4 = FUN_1436ebcb0(uVar6,lVar7,&uStack_60,&uStack_6c,auStack_38);
  if (lVar4 != 0) {
    FUN_143585320(lVar4,param_1);
  }
  return;
}


