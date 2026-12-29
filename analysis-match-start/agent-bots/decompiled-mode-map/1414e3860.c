// Entry: 1414e3860
// Requested addresses: 1414e3911
// Status: ok

undefined8 *
FUN_1414e3860(longlong param_1,undefined8 *param_2,undefined1 param_3,undefined8 param_4)

{
  undefined8 *puVar1;
  int iVar2;
  int iVar3;
  
  iVar3 = 0;
  *param_2 = 0;
  param_2[1] = 0;
  switch(param_3) {
  case 1:
    param_1 = param_1 + 0x1d8;
    break;
  case 2:
    param_1 = param_1 + 0x1f8;
    break;
  case 3:
    param_1 = param_1 + 0x208;
    break;
  case 4:
    param_1 = param_1 + 0x218;
    break;
  case 5:
    param_1 = param_1 + 0x228;
    break;
  case 6:
    param_1 = param_1 + 0x238;
    break;
  case 7:
    param_1 = param_1 + 0x1e8;
    break;
  case 8:
    param_1 = param_1 + 0x248;
    break;
  case 9:
    param_1 = param_1 + 600;
    break;
  case 10:
    param_1 = param_1 + 0x268;
    break;
  default:
    goto switchD_1414e38a9_default;
  }
  FUN_140804c60(param_2,param_1,&IMAGE_DOS_HEADER_140000000,param_4,1);
switchD_1414e38a9_default:
  if ((*(int *)(param_2 + 1) < 2) && ((undefined *)*param_2 != &DAT_144b7e3a8)) {
    *(undefined4 *)(param_2 + 1) = 0;
    iVar2 = *(int *)((longlong)param_2 + 0xc);
    if (iVar2 != 0xf) {
      FUN_140813ba0(param_2,0xf);
      iVar3 = *(int *)(param_2 + 1);
      iVar2 = *(int *)((longlong)param_2 + 0xc);
    }
    *(int *)(param_2 + 1) = iVar3 + 0xf;
    if (iVar2 < iVar3 + 0xf) {
      FUN_1408136b0(param_2,iVar3);
    }
    puVar1 = (undefined8 *)*param_2;
    *puVar1 = 0x41005f0056004c;
    puVar1[1] = 0x69006c006f0067;
    puVar1[2] = 0x50005f00680074;
    *(undefined4 *)(puVar1 + 3) = 0x35002c;
    *(undefined2 *)((longlong)puVar1 + 0x1c) = 0;
  }
  return param_2;
}


