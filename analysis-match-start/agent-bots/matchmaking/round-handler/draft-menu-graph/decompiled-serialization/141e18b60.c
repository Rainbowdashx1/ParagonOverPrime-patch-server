// Entry: 141e18b60
// Requested addresses: 141e18b60
// Status: ok

void FUN_141e18b60(longlong *param_1,longlong *param_2)

{
  byte bVar1;
  int iVar2;
  int iVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  int iVar7;
  undefined8 uVar8;
  longlong *plVar9;
  int aiStackX_8 [2];
  int aiStackX_10 [2];
  undefined8 uStackX_18;
  undefined8 uStackX_20;
  longlong *plStack_1c8;
  undefined8 uStack_1c0;
  undefined *apuStack_1b8 [5];
  byte bStack_18d;
  longlong lStack_120;
  longlong lStack_118;
  undefined8 uStack_110;
  int *piStack_108;
  longlong *plStack_100;
  undefined *puStack_f8;
  undefined8 uStack_f0;
  undefined8 uStack_e8;
  undefined8 uStack_e0;
  undefined8 uStack_d8;
  undefined8 uStack_d0;
  undefined8 uStack_c8;
  undefined8 uStack_c0;
  undefined8 uStack_b8;
  undefined8 uStack_b0;
  undefined8 uStack_a8;
  undefined8 uStack_a0;
  undefined8 uStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  undefined8 uStack_80;
  undefined8 uStack_78;
  undefined8 uStack_70;
  undefined8 uStack_68;
  undefined8 uStack_60;
  longlong **pplStack_58;
  undefined8 uStack_50;
  
  FUN_141f2b7f0();
  (**(code **)(*param_2 + 0x1d8))(param_2,0x145dfb180);
  iVar3 = FUN_141d735e0(param_2,0x145dfb180);
  if (iVar3 < 0x1d) {
    (**(code **)(*param_2 + 0x130))(param_2,param_1 + 5);
  }
  lVar4 = param_1[8];
  (**(code **)(*param_2 + 0x130))(param_2,param_1 + 8);
  if (((*(byte *)(param_2 + 5) & 1) != 0) || ((lVar4 != 0 && (lVar4 != param_1[8])))) {
    FUN_141e16700(param_1 + 6);
  }
  (**(code **)(*param_2 + 0x1d8))(param_2,0x145dfb180);
  (**(code **)(*param_2 + 0x1d8))(param_2,0x145dfb150);
  iVar3 = FUN_141d735e0(param_2,0x145dfb180);
  if (iVar3 < 0x1d) {
    (**(code **)(*param_2 + 0x130))(param_2,param_1 + 9);
  }
  else {
    plVar9 = (longlong *)0x0;
    plStack_1c8 = (longlong *)0x0;
    iVar3 = 0;
    uStack_1c0 = 0;
    if ((*(byte *)(param_2 + 5) & 1) == 0) {
      iVar2 = 0;
      for (lVar4 = param_1[9]; lVar4 != 0; lVar4 = *(longlong *)(lVar4 + 0x28)) {
        iVar7 = iVar2 + 1;
        uStack_1c0._4_4_ = (int)((ulonglong)uStack_1c0 >> 0x20);
        uStack_1c0 = CONCAT44(uStack_1c0._4_4_,iVar7);
        if (iVar3 < iVar7) {
          FUN_1408133f0(&plStack_1c8,iVar2);
          plVar9 = plStack_1c8;
          iVar7 = (int)uStack_1c0;
          iVar3 = uStack_1c0._4_4_;
        }
        plVar9[iVar2] = lVar4;
        iVar2 = iVar7;
      }
      FUN_140dbfd20(param_2,&plStack_1c8);
    }
    else {
      FUN_140dbfd20(param_2,&plStack_1c8);
      if ((int)uStack_1c0 == 0) {
        param_1[9] = 0;
      }
      else {
        if (1 < (int)uStack_1c0) {
          iVar3 = 1;
          plVar9 = plStack_1c8;
          do {
            iVar3 = iVar3 + 1;
            *(longlong *)(*plVar9 + 0x28) = plVar9[1];
            plVar9 = plVar9 + 1;
          } while (iVar3 < (int)uStack_1c0);
        }
        param_1[9] = *plStack_1c8;
        *(undefined8 *)(plStack_1c8[(int)uStack_1c0 + -1] + 0x28) = 0;
      }
    }
    if (plStack_1c8 != (longlong *)0x0) {
      FUN_141ca4720(plStack_1c8);
    }
  }
  iVar3 = FUN_141d735e0(param_2,0x145dfb150);
  if (3 < iVar3) {
    FUN_141e1b4d0(param_1,param_2);
  }
  if ((*(byte *)(param_2 + 5) & 1) == 0) {
    aiStackX_10[0] = (int)param_1[0xd];
    uVar8 = 0xffffffffffffffff;
    if ((*(byte *)(param_2 + 5) & 2) != 0) {
      plVar9 = (longlong *)param_2[1];
      if ((int *)plVar9[1] < (int *)*plVar9 + 1) {
        if ((*(byte *)((longlong)param_2 + 0x29) & 0x20) == 0) {
          (**(code **)(*param_2 + 0x150))(param_2,aiStackX_10,4);
        }
        else {
          FUN_141d78c90(param_2,aiStackX_10);
        }
      }
      else {
        aiStackX_10[0] = *(int *)*plVar9;
        *plVar9 = *plVar9 + 4;
      }
      aiStackX_8[0] = 0;
      uVar8 = (**(code **)(*param_2 + 0x28))(param_2);
      plVar9 = (longlong *)param_2[1];
      if ((ulonglong)plVar9[1] < *plVar9 + 4U) {
        if ((*(byte *)((longlong)param_2 + 0x29) & 0x20) == 0) {
          (**(code **)(*param_2 + 0x150))(param_2,aiStackX_8,4);
        }
        else {
          FUN_141d78c90(param_2,aiStackX_8);
        }
      }
      else {
        *plVar9 = *plVar9 + 4;
      }
    }
    if (DAT_146111968 == '\0') {
      aiStackX_8[0] = 0;
      uVar5 = (**(code **)(*param_2 + 0x28))(param_2);
      uStackX_20 = uVar5;
      plStack_100 = param_1;
      if (((char)param_2[5] < '\0') && (lVar4 = (**(code **)(*param_2 + 0x20))(param_2), lVar4 != 0)
         ) {
        lVar4 = (**(code **)(*param_2 + 0x20))(param_2);
        if ((lVar4 == 0) || (*(int *)(lVar4 + 0x98) != 2)) {
          lVar4 = 0;
        }
        uVar5 = *(undefined8 *)(lVar4 + 0x298);
        bVar1 = *(byte *)(param_2 + 5);
        puStack_f8 = (undefined *)0x0;
        uStack_f0 = 0;
        uStack_68 = 0;
        uStack_e8 = 0;
        uStack_e0 = 0;
        plStack_1c8 = (longlong *)0x0;
        uStack_d8 = 0;
        uStack_d0 = 0;
        uStack_1c0 = 0;
        uStack_c8 = 0;
        uStack_c0 = 0;
        uStackX_18 = 0;
        uStack_b8 = 0;
        uStack_b0 = 0;
        uStack_a8 = 0;
        uStack_a0 = 0;
        uStack_98 = 0;
        uStack_90 = 0;
        uStack_88 = 0;
        uStack_80 = 0;
        uStack_78 = 0;
        uStack_70 = 0;
        FUN_141d710c0(&puStack_f8);
        uStack_60 = 0;
        puStack_f8 = &UNK_14455ba60;
        pplStack_58 = &plStack_1c8;
        uStack_50 = 0;
        func_0x000141d79fe0(&puStack_f8,1);
        (**(code **)(puStack_f8 + 0xd8))(&puStack_f8,bVar1 >> 7);
        *(undefined ***)(lVar4 + 0x298) = &puStack_f8;
        FUN_141d70ec0(apuStack_1b8,param_2);
        apuStack_1b8[0] = &UNK_144f19070;
        piStack_108 = aiStackX_8;
        lStack_118 = 0;
        uStack_110._0_4_ = 0;
        uStack_110 = 0;
        bStack_18d = bStack_18d ^ (bStack_18d ^ *(byte *)(lStack_120 + 0x2b)) & 2;
        if (aiStackX_8[0] < aiStackX_10[0]) {
          do {
            (**(code **)(*param_1 + 0x2c8))(param_1,aiStackX_8,apuStack_1b8);
          } while (aiStackX_8[0] < aiStackX_10[0]);
        }
        if ((int)uStack_110 != 0) {
          plVar9 = (longlong *)(lStack_118 + 0x10);
          iVar3 = (int)uStack_110;
          do {
            if (*plVar9 != 0) {
              FUN_141ca4720();
            }
            plVar9 = plVar9 + 5;
            iVar3 = iVar3 + -1;
          } while (iVar3 != 0);
        }
        if (lStack_118 != 0) {
          FUN_141ca4720(lStack_118);
        }
        func_0x000141d71a60(apuStack_1b8);
        *(undefined8 *)(lVar4 + 0x298) = uVar5;
        (**(code **)(*param_2 + 0x150))(param_2,plStack_1c8,(longlong)(int)uStack_1c0);
        func_0x000141f15a50(lVar4,&plStack_1c8);
        FUN_141d71ab0(&puStack_f8);
        if (plStack_1c8 != (longlong *)0x0) {
          FUN_141ca4720();
        }
        uVar5 = uStackX_20;
      }
      else {
        FUN_141d70ec0(apuStack_1b8,param_2);
        apuStack_1b8[0] = &UNK_144f19070;
        piStack_108 = aiStackX_8;
        lStack_118 = 0;
        uStack_110._0_4_ = 0;
        uStack_110 = 0;
        bStack_18d = bStack_18d ^ (bStack_18d ^ *(byte *)(lStack_120 + 0x2b)) & 2;
        if (aiStackX_8[0] < aiStackX_10[0]) {
          do {
            (**(code **)(*param_1 + 0x2c8))(param_1,aiStackX_8,apuStack_1b8);
          } while (aiStackX_8[0] < aiStackX_10[0]);
        }
        if ((int)uStack_110 != 0) {
          plVar9 = (longlong *)(lStack_118 + 0x10);
          iVar3 = (int)uStack_110;
          do {
            if (*plVar9 != 0) {
              FUN_141ca4720();
            }
            plVar9 = plVar9 + 5;
            iVar3 = iVar3 + -1;
          } while (iVar3 != 0);
        }
        if (lStack_118 != 0) {
          FUN_141ca4720(lStack_118);
        }
        func_0x000141d71a60(apuStack_1b8);
      }
      if (aiStackX_8[0] != aiStackX_10[0]) {
        FUN_141d26a00(&UNK_1444f7ad8,0x7a2,&UNK_144f19390,aiStackX_8[0],aiStackX_10[0]);
        func_0x000141d29aa0();
      }
      if ((*(byte *)(param_2 + 5) & 2) != 0) {
        uVar6 = (**(code **)(*param_2 + 0x28))(param_2);
        (**(code **)(*param_2 + 0x178))(param_2,uVar8);
        plVar9 = (longlong *)param_2[1];
        uStackX_18 = CONCAT44(uStackX_18._4_4_,(int)uVar6 - (int)uVar5);
        if ((undefined4 *)plVar9[1] < (undefined4 *)*plVar9 + 1) {
          if ((*(byte *)((longlong)param_2 + 0x29) & 0x20) == 0) {
            (**(code **)(*param_2 + 0x150))(param_2,&uStackX_18,4);
          }
          else {
            FUN_141d78c90(param_2,&uStackX_18);
          }
        }
        else {
          uStackX_18 = CONCAT44(uStackX_18._4_4_,*(undefined4 *)*plVar9);
          *plVar9 = *plVar9 + 4;
        }
        (**(code **)(*param_2 + 0x178))(param_2,uVar6);
      }
    }
  }
  else {
    FUN_141f63db0(&plStack_1c8,param_1,param_2);
    FUN_141f731f0(&plStack_1c8,param_1,param_2,1);
    lVar4 = FUN_141e10500();
    if (((*(int *)(param_1[2] + 0x38) < *(int *)(lVar4 + 0x38)) ||
        (*(longlong *)(*(longlong *)(param_1[2] + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) !=
         lVar4 + 0x30)) && ((*(uint *)(param_2 + 6) & 0x1000) == 0)) {
      (**(code **)(*param_1 + 0x288))
                (param_1,param_2,CONCAT71((int7)((ulonglong)(lVar4 + 0x30) >> 8),1));
    }
  }
  return;
}


