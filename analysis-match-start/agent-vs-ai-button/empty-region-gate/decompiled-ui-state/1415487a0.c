// Entry: 1415487a0
// Requested addresses: 1415487a0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1415487a0(longlong param_1,undefined8 param_2,char param_3,longlong param_4)

{
  longlong *plVar1;
  short sVar2;
  short sVar3;
  uint uVar4;
  longlong lVar5;
  short *psVar6;
  undefined8 uVar7;
  uint uVar8;
  int iVar9;
  longlong *plVar10;
  bool bVar11;
  short *psStack_78;
  undefined8 uStack_70;
  longlong lStack_68;
  int iStack_60;
  undefined1 auStack_58 [16];
  undefined1 auStack_48 [16];
  undefined1 auStack_38 [32];
  
  plVar1 = (longlong *)(param_1 + -0x220);
  if (plVar1 == (longlong *)0x0) {
    return;
  }
  iVar9 = *(int *)(param_1 + -0x214);
  if (iVar9 < _DAT_1461958d4) {
    uVar8 = iVar9 >> 0x1f & 0xffff;
    uVar4 = iVar9 + uVar8;
    lVar5 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
            (longlong)(int)((uVar4 & 0xffff) - uVar8) * 0x18;
  }
  else {
    lVar5 = 0;
  }
  if ((*(uint *)(lVar5 + 8) >> 0x1d & 1) != 0) {
    return;
  }
  lVar5 = (**(code **)(*plVar1 + 0x160))(plVar1);
  if (lVar5 == 0) {
    return;
  }
  if (*(longlong *)(*(longlong *)(param_1 + 0x40) + 0x88) == 0) {
    return;
  }
  if (param_3 != '\x1c') {
    return;
  }
  psStack_78 = (short *)0x0;
  uStack_70 = 0;
  FUN_141c418e0(param_4,&psStack_78);
  if ((~*(byte *)(param_4 + 0x29) & 1) == 0) goto LAB_141548978;
  if ((int)uStack_70 == _DAT_14609fe18) {
    if (1 < (int)uStack_70) {
      psVar6 = psStack_78;
      do {
        sVar2 = *psVar6;
        sVar3 = *(short *)((longlong)psVar6 + (_DAT_14609fe10 - (longlong)psStack_78));
        if (sVar2 != sVar3) break;
        psVar6 = psVar6 + 1;
      } while (sVar3 != 0);
      bVar11 = sVar2 == sVar3;
      goto LAB_1415488c9;
    }
  }
  else {
    bVar11 = _DAT_14609fe18 + (int)uStack_70 == 1;
LAB_1415488c9:
    if (!bVar11) {
      if ((int)uStack_70 == _DAT_14609fe28) {
        if (1 < (int)uStack_70) {
          psVar6 = psStack_78;
          do {
            sVar2 = *psVar6;
            sVar3 = *(short *)((longlong)psVar6 + (_DAT_14609fe20 - (longlong)psStack_78));
            if (sVar2 != sVar3) break;
            psVar6 = psVar6 + 1;
          } while (sVar3 != 0);
          bVar11 = sVar2 == sVar3;
          goto LAB_141548919;
        }
      }
      else {
        bVar11 = _DAT_14609fe28 + (int)uStack_70 == 1;
LAB_141548919:
        if (!bVar11) {
          if ((int)uStack_70 == _DAT_14609fe38) {
            if (1 < (int)uStack_70) {
              psVar6 = psStack_78;
              do {
                sVar2 = *psVar6;
                sVar3 = *(short *)((longlong)psVar6 + (_DAT_14609fe30 - (longlong)psStack_78));
                if (sVar2 != sVar3) break;
                psVar6 = psVar6 + 1;
              } while (sVar3 != 0);
              bVar11 = sVar2 == sVar3;
              goto LAB_141548966;
            }
          }
          else {
            bVar11 = _DAT_14609fe38 + (int)uStack_70 == 1;
LAB_141548966:
            if (!bVar11) {
              FUN_141529480(plVar1,0);
              goto LAB_141548978;
            }
          }
          *(undefined1 *)(param_1 + 9) = 0;
          lVar5 = (**(code **)(*plVar1 + 0x160))(plVar1);
          if (*(longlong *)(lVar5 + 0x180) == 0) {
            uVar7 = *(undefined8 *)(lVar5 + 0x368);
          }
          else {
            uVar7 = *(undefined8 *)(*(longlong *)(lVar5 + 0x180) + 0xd0);
          }
          lVar5 = func_0x0001439ece80(uVar7,param_1 + 0x28);
          if (lVar5 != 0) {
            FUN_1439f2090(uVar7,*(undefined8 *)(param_1 + 0x28));
          }
          *(undefined8 *)(param_1 + 0x28) = 0;
          uVar7 = (**(code **)(*plVar1 + 0x160))(plVar1);
          uVar7 = FUN_1414e04a0(uVar7);
          func_0x0001414eb700(uVar7);
          FUN_141529480(plVar1,1);
          goto LAB_141548978;
        }
      }
      *(undefined1 *)(param_1 + 9) = 0;
      lVar5 = (**(code **)(*plVar1 + 0x160))(plVar1);
      if (*(longlong *)(lVar5 + 0x180) == 0) {
        uVar7 = *(undefined8 *)(lVar5 + 0x368);
      }
      else {
        uVar7 = *(undefined8 *)(*(longlong *)(lVar5 + 0x180) + 0xd0);
      }
      lVar5 = func_0x0001439ece80(uVar7,param_1 + 0x28);
      if (lVar5 != 0) {
        FUN_1439f2090(uVar7,*(undefined8 *)(param_1 + 0x28));
      }
      *(undefined8 *)(param_1 + 0x28) = 0;
      FUN_14155be30(plVar1);
      goto LAB_141548978;
    }
  }
  *(undefined1 *)(param_1 + 0x26) = 1;
  lVar5 = (**(code **)(*plVar1 + 0x160))(plVar1);
  if (*(longlong *)(lVar5 + 0x180) == 0) {
    uVar7 = *(undefined8 *)(lVar5 + 0x368);
  }
  else {
    uVar7 = *(undefined8 *)(*(longlong *)(lVar5 + 0x180) + 0xd0);
  }
  lVar5 = func_0x0001439ece80(uVar7,param_1 + 0x10);
  if (lVar5 != 0) {
    FUN_1439f2090(uVar7,*(undefined8 *)(param_1 + 0x10));
  }
  *(undefined8 *)(param_1 + 0x10) = 0;
  lVar5 = FUN_14153d080(plVar1);
  FUN_141c56030(*(longlong *)(lVar5 + 0x28) + 0x30,auStack_58);
  FUN_141d5e010(auStack_38,auStack_58);
  lStack_68 = 0;
  iStack_60 = 1;
  FUN_1408637d0(&lStack_68,1);
  FUN_141d5df50(lStack_68,auStack_38);
  uVar7 = FUN_141d64490(auStack_48,&UNK_144b82aa0,&lStack_68);
  FUN_141555080(plVar1,uVar7);
  if (iStack_60 != 0) {
    plVar10 = (longlong *)(lStack_68 + 0x10);
    iVar9 = iStack_60;
    do {
      if (*plVar10 != 0) {
        FUN_141ca4720();
      }
      plVar10 = plVar10 + 4;
      iVar9 = iVar9 + -1;
    } while (iVar9 != 0);
  }
  if (lStack_68 != 0) {
    FUN_141ca4720();
  }
  FUN_1443f2164(auStack_38,0x20,1,&UNK_140abbe60);
  lVar5 = (**(code **)(*plVar1 + 0x160))(plVar1);
  if (*(longlong *)(lVar5 + 0x180) == 0) {
    uVar7 = *(undefined8 *)(lVar5 + 0x368);
  }
  else {
    uVar7 = *(undefined8 *)(*(longlong *)(lVar5 + 0x180) + 0xd0);
  }
  lVar5 = func_0x0001439ece80(uVar7,param_1 + 0x28);
  if (lVar5 != 0) {
    FUN_1439f2090(uVar7,*(undefined8 *)(param_1 + 0x28));
  }
  *(undefined8 *)(param_1 + 0x28) = 0;
  FUN_14155ac60(plVar1);
LAB_141548978:
  if (psStack_78 != (short *)0x0) {
    FUN_141ca4720();
  }
  return;
}


