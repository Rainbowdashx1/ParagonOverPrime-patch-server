// Entry: 141f731f0
// Requested addresses: 141f731f0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_141f731f0(int *param_1,longlong *param_2,longlong *param_3,byte param_4)

{
  byte bVar1;
  longlong lVar2;
  longlong lVar3;
  longlong *plVar4;
  int iVar5;
  int iVar6;
  byte bVar7;
  longlong *plVar8;
  int iVar9;
  undefined1 auStackX_18 [16];
  int aiStack_148 [2];
  longlong lStack_140;
  int iStack_138;
  undefined4 uStack_134;
  undefined1 auStack_130 [8];
  undefined *puStack_128;
  undefined1 *puStack_120;
  longlong *plStack_118;
  int *piStack_110;
  int iStack_108;
  int iStack_104;
  int iStack_100;
  int iStack_fc;
  undefined1 auStack_f8 [16];
  undefined *apuStack_e8 [5];
  byte bStack_bd;
  longlong lStack_50;
  longlong lStack_48;
  undefined8 uStack_40;
  int *piStack_38;
  longlong *plStack_30;
  
  if (((((*(byte *)(param_3 + 5) & 1) == 0) || (param_1[1] < 1)) ||
      (*(longlong *)(param_1 + 2) == -1)) || (DAT_146111968 != '\0')) {
    return 0;
  }
  if (((char)*(byte *)(param_3 + 5) < '\0') &&
     (lVar2 = (**(code **)(*param_3 + 0x20))(param_3), lVar2 != 0)) {
    bVar7 = 1;
  }
  else {
    bVar7 = 0;
  }
  iVar9 = param_1[1];
  lVar2 = *(longlong *)(param_1 + 2);
  if (((int)param_3[8] < 400) || (*(int *)((longlong)param_3 + 0x44) < 0)) {
    bVar1 = 1;
  }
  else {
    bVar1 = 0;
  }
  if ((bVar7 & bVar1) == 0) {
    if (((((param_4 & bVar7) == 0) || ((*(byte *)(param_3 + 5) & 1) == 0)) ||
        (-1 < (char)*(byte *)(param_3 + 5))) ||
       (((lVar3 = (**(code **)(*param_3 + 0x20))(param_3), lVar3 == 0 ||
         (*(int *)(lVar3 + 0x98) != 1)) || ((*(uint *)(lVar3 + 0x298) >> 0x14 & 1) == 0)))) {
      (**(code **)(*param_3 + 0x178))(param_3,*(undefined8 *)(param_1 + 2));
      if (bVar7 != 0) {
        lVar2 = (**(code **)(*param_3 + 0x20))(param_3);
        if ((lVar2 == 0) || (*(int *)(lVar2 + 0x98) != 1)) {
          lVar2 = 0;
        }
        iVar9 = param_1[1];
        lStack_140 = 0;
        uStack_134 = 0;
        iStack_138 = iVar9;
        if (0 < iVar9) {
          FUN_140864320(&lStack_140);
          iVar9 = param_1[1];
        }
        (**(code **)(*param_3 + 0x150))(param_3,lStack_140,(longlong)iVar9);
        (**(code **)(*param_3 + 0x28))(param_3);
        func_0x000141f15a50(lVar2,&lStack_140);
        (**(code **)(*param_3 + 0x178))(param_3,*(undefined8 *)(param_1 + 2));
        if (lStack_140 != 0) {
          FUN_141ca4720();
        }
      }
      iVar9 = *param_1;
      iVar6 = 0;
      iVar5 = *(int *)((longlong)param_2 + 0x6c);
      *(undefined4 *)(param_2 + 0xd) = 0;
      if (iVar5 != iVar9) {
        FUN_1408a34c0(param_2 + 0xc,iVar9);
        iVar6 = (int)param_2[0xd];
        iVar5 = *(int *)((longlong)param_2 + 0x6c);
      }
      iVar9 = *param_1;
      *(int *)(param_2 + 0xd) = iVar9 + iVar6;
      if (iVar5 < iVar9 + iVar6) {
        FUN_140864320(param_2 + 0xc);
      }
      aiStack_148[0] = 0;
      FUN_141d70ec0(apuStack_e8,param_3);
      apuStack_e8[0] = &UNK_144f19070;
      piStack_38 = aiStack_148;
      lStack_48 = 0;
      uStack_40 = 0;
      bStack_bd = bStack_bd ^ (bStack_bd ^ *(byte *)(lStack_50 + 0x2b)) & 2;
      plStack_30 = param_2;
      if (aiStack_148[0] < *param_1) {
        do {
          (**(code **)(*param_2 + 0x2c8))(param_2,aiStack_148,apuStack_e8);
        } while (aiStack_148[0] < *param_1);
      }
      plVar4 = (longlong *)param_2[0x14];
      if ((int)uStack_40 == 0) {
        if (plVar4 != (longlong *)0x0) {
          iVar9 = (int)plVar4[1];
          lVar2 = *plVar4;
          if (iVar9 != 0) {
            plVar8 = (longlong *)(lVar2 + 0x10);
            do {
              if (*plVar8 != 0) {
                FUN_141ca4720();
              }
              plVar8 = plVar8 + 5;
              iVar9 = iVar9 + -1;
            } while (iVar9 != 0);
            lVar2 = *plVar4;
          }
          if (lVar2 != 0) {
            FUN_141ca4720();
          }
          FUN_141a008b0(plVar4,0x10);
          param_2[0x14] = 0;
        }
      }
      else {
        if (plVar4 == (longlong *)0x0) {
          plVar4 = (longlong *)func_0x000141a00890(0x10);
          if (plVar4 == (longlong *)0x0) {
            plVar4 = (longlong *)0x0;
          }
          else {
            *plVar4 = 0;
            plVar4[1] = 0;
          }
          param_2[0x14] = (longlong)plVar4;
        }
        if (plVar4 != &lStack_48) {
          iVar9 = (int)plVar4[1];
          lVar2 = *plVar4;
          if (iVar9 != 0) {
            plVar8 = (longlong *)(lVar2 + 0x10);
            do {
              if (*plVar8 != 0) {
                FUN_141ca4720();
              }
              plVar8 = plVar8 + 5;
              iVar9 = iVar9 + -1;
            } while (iVar9 != 0);
            lVar2 = *plVar4;
          }
          if (lVar2 != 0) {
            FUN_141ca4720();
          }
          *plVar4 = lStack_48;
          lStack_48 = 0;
          *(int *)(plVar4 + 1) = (int)uStack_40;
          *(undefined4 *)((longlong)plVar4 + 0xc) = uStack_40._4_4_;
          uStack_40 = 0;
        }
      }
      if ((int)uStack_40 != 0) {
        plVar4 = (longlong *)(lStack_48 + 0x10);
        iVar9 = (int)uStack_40;
        do {
          if (*plVar4 != 0) {
            FUN_141ca4720();
          }
          plVar4 = plVar4 + 5;
          iVar9 = iVar9 + -1;
        } while (iVar9 != 0);
      }
      if (lStack_48 != 0) {
        FUN_141ca4720();
      }
      func_0x000141d71a60(apuStack_e8);
      (**(code **)(*param_3 + 0x28))(param_3);
      if (_DAT_1461958b4 < *(int *)((longlong)param_2 + 0xc)) {
        *(undefined4 *)(param_2 + 0x13) = 0;
        if (*(int *)((longlong)param_2 + 0x9c) != 0) {
          FUN_140864850(param_2 + 0x12,0);
        }
        FUN_141e0b200(param_2,param_2 + 0x12);
      }
      return 1;
    }
    lStack_140 = (**(code **)(*param_3 + 0x20))(param_3);
    if ((lStack_140 == 0) || (*(int *)(lStack_140 + 0x98) != 1)) {
      lStack_140 = 0;
    }
    puStack_120 = auStackX_18;
    auStackX_18[0] = 0;
    puStack_128 = &UNK_141f670b0;
    lVar3 = FUN_141ca5480(&puStack_128,0x145dfd148);
    iStack_108 = *param_1;
    iStack_104 = param_1[1];
    iStack_100 = param_1[2];
    iStack_fc = param_1[3];
    FUN_141f88ac0(auStack_f8,param_2);
    plStack_118 = &lStack_140;
    piStack_110 = &iStack_108;
    FUN_141f62420(lVar3 + 0x10,auStack_130,&plStack_118,0);
  }
  else {
    iVar5 = *param_1;
    *param_1 = 0;
    FUN_141f683f0(param_1,param_2);
    *param_1 = iVar5;
  }
  (**(code **)(*param_3 + 0x178))(param_3,iVar9 + lVar2);
  return 0;
}


