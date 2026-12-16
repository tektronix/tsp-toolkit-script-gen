import { StatusMsg } from './statusMsg';

export class BannerEntry {
    status: StatusMsg;

    constructor(status: StatusMsg) {
        this.status = status;
    }
};