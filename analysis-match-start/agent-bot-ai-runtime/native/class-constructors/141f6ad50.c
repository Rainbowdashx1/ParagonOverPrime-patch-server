// Entry: 141f6ad50
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141f6ad50(longlong *param_1,undefined8 *param_2)

{
  undefined4 uVar1;
  code *pcVar2;
  undefined8 uVar3;
  uint uVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  longlong lVar7;
  undefined8 *puVar8;
  undefined8 uVar9;
  longlong *plVar10;
  longlong *plVar11;
  undefined1 auStack_828 [32];
  undefined8 uStack_808;
  undefined1 uStack_800;
  undefined8 uStack_7f8;
  undefined8 uStack_7f0;
  int aiStack_7e8 [2];
  undefined1 auStack_7e0 [8];
  longlong alStack_7d8 [2];
  undefined8 uStack_7c8;
  undefined4 uStack_7c0;
  undefined1 auStack_7b8 [8];
  undefined1 auStack_7b0 [8];
  undefined4 uStack_7a8;
  undefined4 uStack_7a4;
  undefined4 uStack_7a0;
  undefined1 auStack_798 [256];
  longlong lStack_698;
  undefined1 auStack_678 [256];
  longlong lStack_578;
  undefined1 auStack_558 [256];
  longlong lStack_458;
  undefined1 auStack_438 [336];
  undefined1 auStack_2e8 [336];
  undefined1 auStack_198 [336];
  ulonglong uStack_48;
  
  uStack_48 = _DAT_146061e68 ^ (ulonglong)auStack_828;
  aiStack_7e8[0] = 0;
  pcVar2 = (code *)param_2[1];
  if ((code *)*param_2 == (code *)0x0) {
    uVar5 = 0;
  }
  else {
    uVar5 = (*(code *)*param_2)();
  }
  if (pcVar2 == (code *)0x0) {
    uVar6 = 0;
  }
  else {
    uVar6 = (*pcVar2)();
  }
  if (*param_1 != 0) goto LAB_141f6b0b4;
  uVar3 = param_2[2];
  uVar1 = *(undefined4 *)((longlong)param_2 + 0x3c);
  if ((*(uint *)(param_2 + 8) & 0x100000) == 0) {
    lVar7 = FUN_140e11dc0(auStack_558,uVar3);
    puVar8 = (undefined8 *)FUN_141d7e0a0(auStack_7b0,*(undefined8 *)(lVar7 + 0x108),1);
    uVar3 = *puVar8;
    uVar9 = FUN_141e10c30();
    uStack_7f0 = 0;
    uStack_7f8 = 0;
    uStack_800 = 0;
    uStack_808 = (ulonglong)uStack_808._4_4_ << 0x20;
    lVar7 = FUN_141f7c040(uVar9,uVar5,uVar3,uVar1);
    if (lVar7 == 0) {
      plVar10 = (longlong *)0x0;
    }
    else {
      uVar5 = FUN_141f63ad0(auStack_198);
      uStack_808 = param_2[5];
      plVar10 = (longlong *)FUN_141e06fd0(lVar7,uVar5,uVar6,*(undefined4 *)(param_2 + 8));
      FUN_141f641c0(auStack_198);
    }
    lStack_698 = lStack_458;
LAB_141f6b024:
    if (lStack_698 != 0) {
      FUN_141ca4720();
    }
  }
  else {
    if (param_2[3] == 0) {
      lVar7 = FUN_140e11dc0(auStack_798,uVar3);
      puVar8 = (undefined8 *)FUN_141d7e0a0(auStack_7e0,*(undefined8 *)(lVar7 + 0x108),1);
      uVar3 = *puVar8;
      uVar9 = FUN_141e10720();
      uStack_7f0 = 0;
      uStack_7f8 = 0;
      uStack_800 = 0;
      uStack_808 = (ulonglong)uStack_808._4_4_ << 0x20;
      lVar7 = FUN_141f7c040(uVar9,uVar5,uVar3,uVar1);
      if (lVar7 == 0) {
        plVar10 = (longlong *)0x0;
      }
      else {
        uVar5 = FUN_141f63ad0(auStack_438);
        uStack_808 = param_2[5];
        plVar10 = (longlong *)FUN_141e06fd0(lVar7,uVar5,uVar6,*(undefined4 *)(param_2 + 8));
        FUN_141f641c0(auStack_438);
      }
      goto LAB_141f6b024;
    }
    lVar7 = FUN_140e11dc0(auStack_678,uVar3);
    puVar8 = (undefined8 *)FUN_141d7e0a0(auStack_7b8,*(undefined8 *)(lVar7 + 0x108),1);
    uVar3 = *puVar8;
    uVar9 = FUN_141e11070();
    uStack_7f0 = 0;
    uStack_7f8 = 0;
    uStack_800 = 0;
    uStack_808 = (ulonglong)uStack_808._4_4_ << 0x20;
    lVar7 = FUN_141f7c040(uVar9,uVar5,uVar3,uVar1);
    if (lVar7 == 0) {
      plVar10 = (longlong *)0x0;
    }
    else {
      uVar5 = FUN_141f63ad0(auStack_2e8);
      uStack_808 = param_2[5];
      plVar10 = (longlong *)FUN_141e07260(lVar7,uVar5,uVar6,*(undefined4 *)(param_2 + 8));
      FUN_141f641c0(auStack_2e8);
    }
    if (lStack_578 != 0) {
      FUN_141ca4720();
    }
    plVar11 = (longlong *)FUN_141d7df70(auStack_7e0,param_2[3],1);
    plVar10[0x1c] = *plVar11;
    plVar11 = (longlong *)FUN_141d7df70(auStack_7e0,param_2[4],1);
    plVar10[0x1d] = *plVar11;
  }
  *param_1 = (longlong)plVar10;
  *(undefined2 *)((longlong)plVar10 + 0xba) = *(undefined2 *)((longlong)param_2 + 0x44);
  *(undefined2 *)((longlong)plVar10 + 0xbc) = *(undefined2 *)((longlong)param_2 + 0x46);
  aiStack_7e8[0] = *(int *)(param_2 + 7);
  alStack_7d8[0] = param_2[6] + (longlong)aiStack_7e8[0] * 8;
  while (aiStack_7e8[0] != 0) {
    uVar4 = (uint)uStack_7c0 >> 8;
    uStack_7c0 = CONCAT31((int3)uVar4,1);
    uStack_7c8._0_4_ = SUB84(plVar10,0);
    uStack_7c8._4_4_ = (undefined4)((ulonglong)plVar10 >> 0x20);
    uStack_7a8 = (undefined4)uStack_7c8;
    uStack_7a4 = uStack_7c8._4_4_;
    uStack_7a0 = uStack_7c0;
    uStack_7c8 = plVar10;
    FUN_141f68a40(&uStack_7a8,alStack_7d8,aiStack_7e8);
  }
  (**(code **)(*plVar10 + 0x278))(plVar10);
  FUN_141e1da80(plVar10,0);
LAB_141f6b0b4:
  FUN_1443f1b00(uStack_48 ^ (ulonglong)auStack_828);
  return;
}


