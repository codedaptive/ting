pragma solidity ^0.8.20;

import {Context} from "./Context.sol";

abstract contract ERC2771Context is Context {
    function _msgSender() internal view virtual override returns (address) {
        return msg.sender;
    }
}
