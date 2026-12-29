// Entry: 141f86790
// Requested addresses: 141f86790
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141f86790(undefined8 param_1,longlong param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  byte bVar3;
  ushort uVar4;
  undefined4 uVar5;
  ushort *puVar6;
  longlong *plVar7;
  longlong *plVar8;
  code *pcVar9;
  undefined8 uVar10;
  bool bVar11;
  ushort uVar12;
  char cVar13;
  undefined8 *puVar14;
  undefined8 uVar15;
  undefined8 *puVar16;
  undefined8 *puVar17;
  longlong lVar18;
  byte *pbVar19;
  longlong *plVar20;
  int iVar21;
  undefined1 *puVar22;
  ulonglong uVar23;
  uint uVar24;
  int iVar25;
  undefined1 auStack_248 [32];
  uint auStack_228 [2];
  undefined8 uStack_220;
  undefined8 uStack_218;
  undefined4 uStack_210;
  int iStack_20c;
  longlong lStack_208;
  undefined8 uStack_200;
  undefined8 uStack_1f8;
  undefined4 *puStack_1f0;
  undefined4 uStack_1e8;
  undefined4 *puStack_1e0;
  undefined4 uStack_1d8;
  undefined8 uStack_1d0;
  undefined8 uStack_1c8;
  longlong lStack_1c0;
  undefined8 uStack_1b8;
  longlong lStack_1b0;
  longlong alStack_1a8 [2];
  undefined4 auStack_198 [2];
  undefined8 uStack_190;
  longlong *plStack_188;
  undefined4 uStack_180;
  undefined4 auStack_178 [2];
  longlong lStack_170;
  longlong *plStack_168;
  undefined4 uStack_160;
  undefined1 auStack_158 [8];
  longlong *plStack_150;
  undefined1 auStack_140 [8];
  longlong *plStack_138;
  undefined1 auStack_128 [8];
  longlong *plStack_120;
  undefined1 auStack_110 [8];
  longlong *plStack_108;
  undefined1 auStack_f8 [16];
  undefined1 auStack_e8 [16];
  undefined1 auStack_d8 [24];
  undefined1 auStack_c0 [24];
  undefined4 uStack_a8;
  undefined4 uStack_a0;
  undefined4 uStack_9c;
  undefined8 uStack_98;
  longlong *plStack_90;
  undefined4 uStack_88;
  char cStack_80;
  undefined4 uStack_78;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  undefined8 uStack_68;
  longlong *plStack_60;
  undefined4 uStack_58;
  char cStack_50;
  ulonglong uStack_48;
  
  uStack_48 = _DAT_146061e68 ^ (ulonglong)auStack_228;
  puVar6 = *(ushort **)(param_2 + 0x20);
  uVar4 = *puVar6;
  *(ushort **)(param_2 + 0x20) = puVar6 + 1;
  auStack_228[0] = (uint)uVar4;
  iStack_20c = *(int *)(puVar6 + 1);
  *(ushort **)(param_2 + 0x20) = puVar6 + 3;
  *(undefined8 *)(param_2 + 0x30) = 0;
  *(undefined8 *)(param_2 + 0x38) = 0;
  uVar12 = puVar6[3];
  *(longlong *)(param_2 + 0x20) = (longlong)puVar6 + 7;
  uStack_200 = param_1;
  uStack_1f8 = param_3;
  (**(code **)((ulonglong)(byte)uVar12 * 8 + 0x146194490))
            (*(undefined8 *)(param_2 + 0x18),param_2,0);
  lStack_208 = *(longlong *)(param_2 + 0x38);
  plVar7 = *(longlong **)(param_2 + 0x30);
  uVar24 = (uint)uVar4;
  if (lStack_208 == 0) {
    if (plVar7 == (longlong *)0x0) {
      uStack_220 = 0;
      uStack_218 = 0;
      FUN_140813ba0(&uStack_220,5);
      iVar21 = (int)uStack_218 + 5;
      uStack_218 = CONCAT44(uStack_218._4_4_,iVar21);
      if (uStack_218._4_4_ < iVar21) {
        FUN_1408136b0(&uStack_220);
      }
      FUN_141c6cfd0(uStack_220,&DAT_1444f7ae8,10);
    }
    else {
      FUN_141d8d130(plVar7 + 5,&uStack_220);
    }
    puVar14 = (undefined8 *)FUN_141ca4b90(auStack_d8,&uStack_220);
    uVar15 = FUN_141ca3870(auStack_140,&UNK_144f3ee40,&UNK_144f3e668,&UNK_144f3ee10);
    puVar16 = (undefined8 *)FUN_141cc5630(auStack_f8,uVar15);
    uStack_98 = *puVar14;
    plStack_90 = (longlong *)puVar14[1];
    uStack_a8 = 4;
    if (plStack_90 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_90 + 1) = (int)plStack_90[1] + 1;
      UNLOCK();
    }
    uStack_88 = *(undefined4 *)(puVar14 + 2);
    cStack_80 = '\x01';
    puStack_1f0 = (undefined4 *)0x0;
    uStack_1e8 = 1;
    FUN_1408131c0(&puStack_1f0,1);
    *puStack_1f0 = uStack_a8;
    *(ulonglong *)(puStack_1f0 + 2) = CONCAT44(uStack_9c,uStack_a0);
    *(ulonglong *)(puStack_1f0 + 2) = CONCAT44(uStack_9c,uStack_a0);
    puStack_1f0[2] = uStack_a0;
    *(ulonglong *)(puStack_1f0 + 2) = CONCAT44(uStack_9c,uStack_a0);
    *(undefined1 *)(puStack_1f0 + 10) = 0;
    if (cStack_80 != '\0') {
      *(undefined8 *)(puStack_1f0 + 4) = uStack_98;
      *(longlong **)(puStack_1f0 + 6) = plStack_90;
      if (plStack_90 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_90 + 1) = (int)plStack_90[1] + 1;
        UNLOCK();
      }
      puStack_1f0[8] = uStack_88;
      *(undefined1 *)(puStack_1f0 + 10) = 1;
    }
    uStack_1c8 = *puVar16;
    lStack_1c0 = puVar16[1];
    if (lStack_1c0 != 0) {
      LOCK();
      *(int *)(lStack_1c0 + 8) = *(int *)(lStack_1c0 + 8) + 1;
      UNLOCK();
    }
    puVar17 = (undefined8 *)FUN_141ca38d0(auStack_158,&uStack_1c8,&puStack_1f0);
    plVar20 = (longlong *)puVar17[1];
    uStack_1d0 = *puVar17;
    if (plVar20 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar20 + 1) = (int)plVar20[1] + 1;
      UNLOCK();
    }
    uStack_210 = *(undefined4 *)(puVar17 + 2);
    if (plStack_150 != (longlong *)0x0) {
      LOCK();
      plVar8 = plStack_150 + 1;
      lVar18 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        (**(code **)*plStack_150)(plStack_150);
        LOCK();
        piVar1 = (int *)((longlong)plStack_150 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plStack_150 + 8))(plStack_150,1);
        }
      }
    }
    FUN_1408056c0(&puStack_1f0);
    plVar8 = plStack_90;
    if ((cStack_80 != '\0') && (cStack_80 = '\0', plStack_90 != (longlong *)0x0)) {
      LOCK();
      plVar2 = plStack_90 + 1;
      lVar18 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        (**(code **)*plStack_90)(plStack_90);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8,1);
        }
      }
    }
    plVar8 = (longlong *)puVar16[1];
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar8 + 1;
      lVar18 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        (**(code **)*plVar8)(plVar8);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8,1);
        }
      }
    }
    plVar8 = (longlong *)puVar14[1];
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar8 + 1;
      lVar18 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        (**(code **)*plVar8)(plVar8);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8,1);
        }
      }
    }
    uStack_190 = uStack_1d0;
    auStack_198[0] = 5;
    if (plVar20 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar20 + 1) = (int)plVar20[1] + 1;
      UNLOCK();
    }
    uStack_180 = uStack_210;
    plStack_188 = plVar20;
    if (plVar20 != (longlong *)0x0) {
      LOCK();
      plVar8 = plVar20 + 1;
      lVar18 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        (**(code **)*plVar20)(plVar20);
        LOCK();
        piVar1 = (int *)((longlong)plVar20 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plVar20 + 8))(plVar20,1);
        }
      }
    }
    if (plStack_138 != (longlong *)0x0) {
      LOCK();
      plVar20 = plStack_138 + 1;
      lVar18 = *plVar20;
      *(int *)plVar20 = (int)*plVar20 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        (**(code **)*plStack_138)(plStack_138);
        LOCK();
        piVar1 = (int *)((longlong)plStack_138 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plStack_138 + 8))(plStack_138,1);
        }
      }
    }
    if (uStack_220 != 0) {
      FUN_141ca4720();
    }
    FUN_141f7f360(uStack_200,param_2,auStack_198);
    plVar20 = plStack_188;
    if (plStack_188 != (longlong *)0x0) {
      LOCK();
      plVar8 = plStack_188 + 1;
      lVar18 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        (**(code **)*plStack_188)(plStack_188);
        LOCK();
        piVar1 = (int *)((longlong)plVar20 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plVar20 + 8))(plVar20,1);
        }
      }
    }
    uVar24 = auStack_228[0];
  }
  puVar22 = auStack_248;
  iVar25 = 0;
  bVar11 = false;
  iVar21 = *(int *)((longlong)plVar7 + 0x3c) * (int)plVar7[7];
  if (iVar21 == 0) {
    uVar23 = 0;
  }
  else {
    lVar18 = FUN_1443f2050();
    puVar22 = auStack_248 + -lVar18;
    uVar23 = (longlong)auStack_228 + -lVar18 + 0xf & 0xfffffffffffffff0;
  }
  if ((*(uint *)(plVar7 + 8) >> 9 & 1) == 0) {
    pcVar9 = *(code **)(*plVar7 + 0xf8);
    *(undefined1 **)(puVar22 + -8) = &LAB_141f86c4e;
    (*pcVar9)(plVar7,uVar23);
  }
  else {
    *(undefined8 *)(puVar22 + -8) = 0x141f86c3d;
    func_0x0001443f7460(uVar23,0,(longlong)iVar21);
  }
  if (uVar24 != 0) {
    pbVar19 = *(byte **)(param_2 + 0x20);
    do {
      bVar3 = *pbVar19;
      *(byte **)(param_2 + 0x20) = pbVar19 + 1;
      uVar15 = *(undefined8 *)(param_2 + 0x18);
      pcVar9 = *(code **)((ulonglong)bVar3 * 8 + 0x146194490);
      *(undefined8 *)(puVar22 + -8) = 0x141f86c81;
      (*pcVar9)(uVar15,param_2,uVar23);
      lVar18 = lStack_208;
      iVar21 = **(int **)(param_2 + 0x20);
      *(int **)(param_2 + 0x20) = *(int **)(param_2 + 0x20) + 1;
      if (lStack_208 != 0) {
        pcVar9 = *(code **)(*plVar7 + 0x88);
        *(undefined8 *)(puVar22 + -8) = 0x141f86cae;
        cVar13 = (*pcVar9)(plVar7,lVar18,uVar23,0);
        uVar15 = uStack_1f8;
        if (cVar13 != '\0') {
          bVar3 = **(byte **)(param_2 + 0x20);
          *(byte **)(param_2 + 0x20) = *(byte **)(param_2 + 0x20) + 1;
          uVar10 = *(undefined8 *)(param_2 + 0x18);
          pcVar9 = *(code **)((ulonglong)bVar3 * 8 + 0x146194490);
          *(undefined8 *)(puVar22 + -8) = 0x141f86cf2;
          (*pcVar9)(uVar10,param_2,uVar15);
          bVar11 = true;
          break;
        }
      }
      iVar25 = iVar25 + 1;
      pbVar19 = (byte *)(*(longlong *)(*(longlong *)(param_2 + 0x10) + 0x60) + (longlong)iVar21);
      *(byte **)(param_2 + 0x20) = pbVar19;
    } while (iVar25 < (int)auStack_228[0]);
  }
  if ((~(byte)((ulonglong)plVar7[8] >> 0x24) & 1) != 0) {
    pcVar9 = *(code **)(*plVar7 + 0xf0);
    *(undefined1 **)(puVar22 + -8) = &LAB_141f86d12;
    (*pcVar9)(plVar7,uVar23);
  }
  if (bVar11) {
    *(longlong *)(param_2 + 0x20) =
         (longlong)iStack_20c + *(longlong *)(*(longlong *)(param_2 + 0x10) + 0x60);
  }
  else {
    *(undefined8 *)(puVar22 + -8) = 0x141f86d3c;
    FUN_141d8d130(plVar7 + 5,alStack_1a8);
    *(undefined8 *)(puVar22 + -8) = 0x141f86d4f;
    puVar14 = (undefined8 *)FUN_141ca4b90(auStack_c0,alStack_1a8);
    *(undefined8 *)(puVar22 + -8) = 0x141f86d73;
    uVar15 = FUN_141ca3870(auStack_110,&UNK_144f3ef10,&UNK_144f3e668,&UNK_144f3eee0);
    *(undefined8 *)(puVar22 + -8) = 0x141f86d82;
    puVar16 = (undefined8 *)FUN_141cc5630(auStack_e8,uVar15);
    uStack_68 = *puVar14;
    plStack_60 = (longlong *)puVar14[1];
    uStack_78 = 4;
    if (plStack_60 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_60 + 1) = (int)plStack_60[1] + 1;
      UNLOCK();
    }
    uStack_58 = *(undefined4 *)(puVar14 + 2);
    cStack_50 = '\x01';
    puStack_1e0 = (undefined4 *)0x0;
    uStack_1d8 = 1;
    *(undefined8 *)(puVar22 + -8) = 0x141f86de0;
    FUN_1408131c0(&puStack_1e0,1);
    *puStack_1e0 = uStack_78;
    *(ulonglong *)(puStack_1e0 + 2) = CONCAT44(uStack_6c,uStack_70);
    *(ulonglong *)(puStack_1e0 + 2) = CONCAT44(uStack_6c,uStack_70);
    puStack_1e0[2] = uStack_70;
    *(ulonglong *)(puStack_1e0 + 2) = CONCAT44(uStack_6c,uStack_70);
    *(undefined1 *)(puStack_1e0 + 10) = 0;
    if (cStack_50 != '\0') {
      *(undefined8 *)(puStack_1e0 + 4) = uStack_68;
      *(longlong **)(puStack_1e0 + 6) = plStack_60;
      if (plStack_60 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_60 + 1) = (int)plStack_60[1] + 1;
        UNLOCK();
      }
      puStack_1e0[8] = uStack_58;
      *(undefined1 *)(puStack_1e0 + 10) = 1;
    }
    uStack_1b8 = *puVar16;
    lStack_1b0 = puVar16[1];
    if (lStack_1b0 != 0) {
      LOCK();
      *(int *)(lStack_1b0 + 8) = *(int *)(lStack_1b0 + 8) + 1;
      UNLOCK();
    }
    *(undefined8 *)(puVar22 + -8) = 0x141f86e81;
    plVar20 = (longlong *)FUN_141ca38d0(auStack_128,&uStack_1b8,&puStack_1e0);
    plVar7 = (longlong *)plVar20[1];
    lStack_208 = *plVar20;
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
      UNLOCK();
    }
    uVar5 = (undefined4)plVar20[2];
    if (plStack_120 != (longlong *)0x0) {
      LOCK();
      plVar20 = plStack_120 + 1;
      lVar18 = *plVar20;
      *(int *)plVar20 = (int)*plVar20 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        pcVar9 = *(code **)*plStack_120;
        *(undefined8 *)(puVar22 + -8) = 0x141f86eba;
        (*pcVar9)(plStack_120);
        LOCK();
        piVar1 = (int *)((longlong)plStack_120 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          pcVar9 = *(code **)(*plStack_120 + 8);
          *(undefined1 **)(puVar22 + -8) = &LAB_141f86ed5;
          (*pcVar9)(plStack_120,1);
        }
      }
    }
    *(undefined8 *)(puVar22 + -8) = 0x141f86ede;
    FUN_1408056c0(&puStack_1e0);
    plVar20 = plStack_60;
    if ((cStack_50 != '\0') && (cStack_50 = '\0', plStack_60 != (longlong *)0x0)) {
      LOCK();
      plVar8 = plStack_60 + 1;
      lVar18 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        pcVar9 = *(code **)*plStack_60;
        *(undefined8 *)(puVar22 + -8) = 0x141f86f0f;
        (*pcVar9)(plVar20);
        LOCK();
        piVar1 = (int *)((longlong)plVar20 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          pcVar9 = *(code **)(*plVar20 + 8);
          *(undefined1 **)(puVar22 + -8) = &LAB_141f86f2a;
          (*pcVar9)(plVar20,1);
        }
      }
    }
    plVar20 = (longlong *)puVar16[1];
    if (plVar20 != (longlong *)0x0) {
      LOCK();
      plVar8 = plVar20 + 1;
      lVar18 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        pcVar9 = *(code **)*plVar20;
        *(undefined8 *)(puVar22 + -8) = 0x141f86f48;
        (*pcVar9)(plVar20);
        LOCK();
        piVar1 = (int *)((longlong)plVar20 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          pcVar9 = *(code **)(*plVar20 + 8);
          *(undefined1 **)(puVar22 + -8) = &LAB_141f86f63;
          (*pcVar9)(plVar20,1);
        }
      }
    }
    plVar20 = (longlong *)puVar14[1];
    if (plVar20 != (longlong *)0x0) {
      LOCK();
      plVar8 = plVar20 + 1;
      lVar18 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        pcVar9 = *(code **)*plVar20;
        *(undefined8 *)(puVar22 + -8) = 0x141f86f82;
        (*pcVar9)(plVar20);
        LOCK();
        piVar1 = (int *)((longlong)plVar20 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          pcVar9 = *(code **)(*plVar20 + 8);
          *(undefined1 **)(puVar22 + -8) = &LAB_141f86f9d;
          (*pcVar9)(plVar20,1);
        }
      }
    }
    lStack_170 = lStack_208;
    auStack_178[0] = 5;
    plStack_168 = plVar7;
    uStack_160 = uVar5;
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
      UNLOCK();
      LOCK();
      plVar20 = plVar7 + 1;
      lVar18 = *plVar20;
      *(int *)plVar20 = (int)*plVar20 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        pcVar9 = *(code **)*plVar7;
        *(undefined8 *)(puVar22 + -8) = 0x141f86fe2;
        (*pcVar9)(plVar7);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          pcVar9 = *(code **)(*plVar7 + 8);
          *(undefined1 **)(puVar22 + -8) = &LAB_141f86ffc;
          (*pcVar9)(plVar7,1);
        }
      }
    }
    if (plStack_108 != (longlong *)0x0) {
      LOCK();
      plVar7 = plStack_108 + 1;
      lVar18 = *plVar7;
      *(int *)plVar7 = (int)*plVar7 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        pcVar9 = *(code **)*plStack_108;
        *(undefined8 *)(puVar22 + -8) = 0x141f8701c;
        (*pcVar9)(plStack_108);
        LOCK();
        piVar1 = (int *)((longlong)plStack_108 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          pcVar9 = *(code **)(*plStack_108 + 8);
          *(undefined1 **)(puVar22 + -8) = &LAB_141f87036;
          (*pcVar9)(plStack_108,1);
        }
      }
    }
    if (alStack_1a8[0] != 0) {
      *(undefined1 **)(puVar22 + -8) = &LAB_141f87047;
      FUN_141ca4720();
    }
    uVar15 = uStack_200;
    *(undefined8 *)(puVar22 + -8) = 0x141f8705a;
    FUN_141f7f360(uVar15,param_2,auStack_178);
    uVar10 = uStack_1f8;
    bVar3 = **(byte **)(param_2 + 0x20);
    *(byte **)(param_2 + 0x20) = *(byte **)(param_2 + 0x20) + 1;
    uVar15 = *(undefined8 *)(param_2 + 0x18);
    pcVar9 = *(code **)((ulonglong)bVar3 * 8 + 0x146194490);
    *(undefined8 *)(puVar22 + -8) = 0x141f87080;
    (*pcVar9)(uVar15,param_2,uVar10);
    plVar7 = plStack_168;
    if (plStack_168 != (longlong *)0x0) {
      LOCK();
      plVar20 = plStack_168 + 1;
      lVar18 = *plVar20;
      *(int *)plVar20 = (int)*plVar20 + -1;
      UNLOCK();
      if ((int)lVar18 == 1) {
        pcVar9 = *(code **)*plStack_168;
        *(undefined8 *)(puVar22 + -8) = 0x141f870a0;
        (*pcVar9)(plVar7);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          pcVar9 = *(code **)(*plVar7 + 8);
          *(undefined1 **)(puVar22 + -8) = &LAB_141f870b5;
          (*pcVar9)(plVar7,1);
        }
      }
    }
  }
  uVar23 = uStack_48 ^ (ulonglong)auStack_228;
  *(undefined8 *)(puVar22 + -8) = 0x141f870c4;
  FUN_1443f1b00(uVar23);
  return;
}


